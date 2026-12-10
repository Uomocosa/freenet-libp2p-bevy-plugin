use std::time::Duration;

use freenet_libp2p_bevy_plugin::lobby_room::testing::{LobbyStatus, LobbyTarget};
use freenet_libp2p_bevy_plugin::testing::Key;
use serde_json::Value;

use super::{AppProcess, Deadlines, LogFile, UiPeer, poll_until};

const JOIN_FAILURE_BUDGET: Duration = Duration::from_secs(180);

/// The lobby actions every app shares: create, join, membership, all through the default UI.
pub struct LobbyPeer {
    name: String,
    peer: AppProcess,
    deadlines: Deadlines,
}

impl LobbyPeer {
    #[must_use]
    pub fn new(name: &str, peer: AppProcess, deadlines: Deadlines) -> Self {
        Self {
            name: name.to_string(),
            peer,
            deadlines,
        }
    }

    fn ui(&self) -> UiPeer<'_> {
        UiPeer::new(&self.name, &self.peer, self.deadlines)
    }

    #[must_use]
    pub const fn deadlines(&self) -> Deadlines {
        self.deadlines
    }

    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    #[must_use]
    pub const fn peer(&self) -> &AppProcess {
        &self.peer
    }

    /// # Errors
    /// Returns an error if the room cannot be created and joined.
    pub async fn create_room(&self, room: &str) -> Result<(), String> {
        self.create_room_timed(room).await.map(|_| ())
    }

    /// Creates `room` and returns the time (day millis, UTC) the create button was pressed.
    ///
    /// # Errors
    /// Returns an error if the room cannot be created and joined.
    pub async fn create_room_timed(&self, room: &str) -> Result<u64, String> {
        self.attempt_create_room(room)
            .await
            .map_err(|error| self.peer.explain(&error))
    }

    /// Types `room` with one extra character, presses Backspace to delete it, then creates the
    /// room: the joined room must be `room`, so the deletion reached the room name.
    ///
    /// # Errors
    /// Returns an error if the room cannot be created and joined under the name `room`.
    pub async fn create_room_after_backspace(&self, room: &str) -> Result<(), String> {
        self.attempt_create_room_after_backspace(room)
            .await
            .map_err(|error| self.peer.explain(&error))
    }

    async fn attempt_create_room(&self, room: &str) -> Result<u64, String> {
        self.ui().click(LobbyTarget::RoomNameInput).await?;
        self.ui().type_text(room).await?;
        self.submit_room(room).await
    }

    async fn attempt_create_room_after_backspace(&self, room: &str) -> Result<(), String> {
        self.ui().click(LobbyTarget::RoomNameInput).await?;
        self.ui()
            .keys()
            .text(&format!("{room}x"))
            .tap(Key::Backspace)
            .send()
            .await?;
        self.submit_room(room).await.map(|_| ())
    }

    async fn submit_room(&self, room: &str) -> Result<u64, String> {
        poll_until(
            &format!("{}: create button enabled", self.name),
            self.deadlines.action(),
            async || self.ui().locate(LobbyTarget::CreateRoomButton).await,
            |found| found.is_some_and(|node| !node.disabled),
        )
        .await?;
        self.ui().click(LobbyTarget::CreateRoomButton).await?;
        let pressed = self.app_press_time("create", room).await?;
        self.wait_until_joined(room, self.deadlines.action())
            .await?;
        Ok(pressed)
    }

    /// # Errors
    /// Returns an error if the room is never listed or the join does not complete.
    pub async fn join_room(&self, room: &str) -> Result<(), String> {
        self.join_room_timed(room).await.map(|_| ())
    }

    /// Joins `room` and returns the time (day millis, UTC) the room button was pressed.
    ///
    /// # Errors
    /// Returns an error if the room is never listed or the join does not complete.
    pub async fn join_room_timed(&self, room: &str) -> Result<u64, String> {
        self.attempt_join_room(room)
            .await
            .map_err(|error| self.peer.explain(&error))
    }

    async fn attempt_join_room(&self, room: &str) -> Result<u64, String> {
        self.await_room_listed(room).await?;
        self.ui().click(LobbyTarget::Room(room.to_string())).await?;
        self.ui()
            .click(LobbyTarget::EnterRoomButton(room.to_string()))
            .await?;
        let pressed = self.app_press_time("join", room).await?;
        self.wait_until_joined(room, self.deadlines.action())
            .await?;
        Ok(pressed)
    }

    /// The time of day (millis, UTC) the app logged `ui <verb> room=<room>`, i.e. the moment it
    /// really saw the press, polled until the action deadline.
    async fn app_press_time(&self, verb: &str, room: &str) -> Result<u64, String> {
        poll_until(
            &format!("{}: app logged `ui {verb} room={room}`", self.name),
            self.deadlines.action(),
            async || Ok(press_time_in(&self.peer.log, verb, room)),
            Option::is_some,
        )
        .await?
        .ok_or_else(|| format!("{}: no `ui {verb} room={room}` line", self.name))
    }

    /// Waits until the lobby lists `room`.
    ///
    /// # Errors
    /// Returns an error if the room is never listed.
    pub async fn wait_until_room_listed(&self, room: &str) -> Result<(), String> {
        self.await_room_listed(room)
            .await
            .map_err(|error| self.peer.explain(&error))
    }

    async fn await_room_listed(&self, room: &str) -> Result<(), String> {
        poll_until(
            &format!("{}: room {room} listed", self.name),
            self.deadlines.lobby(),
            async || self.lobby_status().await,
            |status| status.rooms.iter().any(|listed| listed == room),
        )
        .await
        .map(|_| ())
    }

    async fn wait_until_joined(&self, room: &str, deadline: Duration) -> Result<(), String> {
        poll_until(
            &format!("{}: joined room {room}", self.name),
            deadline,
            async || self.lobby_status().await,
            |status| status.joined_room.as_deref() == Some(room),
        )
        .await?;
        Ok(())
    }

    /// Waits until the joined room lists `others` remote members (the peer itself is not counted).
    ///
    /// # Errors
    /// Returns an error if the remote member count never reaches `others`.
    pub async fn wait_until_room_has_other_members(&self, others: usize) -> Result<(), String> {
        let outcome = poll_until(
            &format!("{}: room lists {others} other members", self.name),
            self.deadlines.lobby(),
            async || self.lobby_status().await,
            |status| status.other_members == others,
        )
        .await;
        outcome
            .map(|_| ())
            .map_err(|error| self.peer.explain(&error))
    }

    /// # Errors
    /// Returns an error if the remote member count never reaches `others` or more.
    pub async fn wait_until_room_has_at_least_other_members(
        &self,
        others: usize,
    ) -> Result<(), String> {
        self.wait_until_other_members(&format!("at least {others}"), |count| count >= others)
            .await
    }

    /// # Errors
    /// Returns an error if the remote member count never drops to `others` or fewer.
    pub async fn wait_until_room_has_at_most_other_members(
        &self,
        others: usize,
    ) -> Result<(), String> {
        self.wait_until_other_members(&format!("at most {others}"), |count| count <= others)
            .await
    }

    async fn wait_until_other_members(
        &self,
        bound: &str,
        done: impl Fn(usize) -> bool,
    ) -> Result<(), String> {
        poll_until(
            &format!("{}: room lists {bound} other members", self.name),
            self.deadlines.lobby(),
            async || self.lobby_status().await,
            |status| done(status.other_members),
        )
        .await
        .map(|_| ())
        .map_err(|error| self.peer.explain(&error))
    }

    /// Clicks `room` expecting the join to fail, and returns the reason.
    ///
    /// The failure is the one `join_failure_reason` applies: a recorded `join_error`, or no room
    /// joined while the fetched lobby does not list `room`. A room that is not listed at all is
    /// such a failure as soon as the lobby is fetched, since the room cannot be clicked.
    ///
    /// # Errors
    /// Returns an error if no failure is recorded before the deadline.
    pub async fn join_room_expecting_failure(&self, room: &str) -> Result<String, String> {
        self.attempt_join_expecting_failure(room)
            .await
            .map_err(|error| self.peer.explain(&error))
    }

    async fn attempt_join_expecting_failure(&self, room: &str) -> Result<String, String> {
        let fetched = poll_until(
            &format!("{}: lobby fetched", self.name),
            self.deadlines.lobby(),
            async || self.lobby_status().await,
            |status| status.lobby_fetched,
        )
        .await?;
        if !fetched.rooms.iter().any(|listed| listed == room) {
            return Ok(format!("room {room} is not listed"));
        }
        self.ui().click(LobbyTarget::Room(room.to_string())).await?;
        let _ = self
            .ui()
            .click(LobbyTarget::EnterRoomButton(room.to_string()))
            .await;
        let outcome = poll_until(
            &format!("{}: join of {room} fails", self.name),
            self.deadlines.scaled(JOIN_FAILURE_BUDGET),
            async || self.lobby_status().await,
            |status| join_failure(status, room).is_some(),
        )
        .await?;
        join_failure(&outcome, room)
            .ok_or_else(|| format!("{}: join of {room} ended without a failure", self.name))
    }

    /// Waits until the lobby has been fetched and no longer lists `room`.
    ///
    /// # Errors
    /// Returns an error if the room is still listed at the deadline.
    pub async fn wait_until_room_gone(&self, room: &str) -> Result<(), String> {
        self.wait_until_room_gone_within(room, self.deadlines.lobby())
            .await
    }

    /// Waits until the lobby has been fetched and no longer lists `room`, for `deadline`.
    ///
    /// # Errors
    /// Returns an error if the room is still listed at `deadline`.
    pub async fn wait_until_room_gone_within(
        &self,
        room: &str,
        deadline: Duration,
    ) -> Result<(), String> {
        poll_until(
            &format!("{}: room {room} gone", self.name),
            deadline,
            async || self.lobby_status().await,
            |status| status.lobby_fetched && !status.rooms.iter().any(|listed| listed == room),
        )
        .await
        .map(|_| ())
        .map_err(|error| self.peer.explain(&error))
    }

    /// Leaves the joined room through the Esc menu: Escape, the menu's Leave button, then Yes.
    ///
    /// # Errors
    /// Returns an error if a leave control never appears or the room stays joined.
    pub async fn leave_room(&self) -> Result<(), String> {
        self.attempt_leave_room()
            .await
            .map_err(|error| self.peer.explain(&error))
    }

    async fn attempt_leave_room(&self) -> Result<(), String> {
        self.ui().press_key(Key::Escape).await?;
        self.ui().click(LobbyTarget::EscMenuLeaveButton).await?;
        self.ui().click(LobbyTarget::LeaveYesButton).await?;
        poll_until(
            &format!("{}: left the joined room", self.name),
            self.deadlines.action(),
            async || self.lobby_status().await,
            |status| status.joined_room.is_none(),
        )
        .await
        .map(|_| ())
    }

    /// # Errors
    /// Returns an error if the app cannot be killed.
    pub fn kill(&mut self) -> Result<(), String> {
        self.peer.kill()
    }

    /// Names the peer, its last lobby status, and its filtered log tail, for failure messages.
    pub async fn describe(&self) -> String {
        let status = self.lobby_status().await;
        self.peer
            .explain(&format!("{}: lobby status {status:?}", self.name))
    }

    /// # Errors
    /// Returns an error if the lobby status cannot be read.
    pub async fn lobby_status(&self) -> Result<LobbyStatus, String> {
        self.peer.call("lobby/status", Value::Null).await
    }

    /// # Errors
    /// Returns an error if the app does not answer or does not exit cleanly.
    pub async fn exit(mut self) -> Result<(), String> {
        self.peer.exit().await
    }
}

/// The failure a join of `room` has recorded: `join_error`, or no room joined while the fetched
/// lobby does not list `room`. Mirrors the deleted `LobbyStep::join_failure_reason`.
fn join_failure(status: &LobbyStatus, room: &str) -> Option<String> {
    if let Some(error) = &status.join_error {
        return Some(error.clone());
    }
    let gone = status.joined_room.is_none()
        && status.lobby_fetched
        && !status.rooms.iter().any(|listed| listed == room);
    gone.then(|| format!("room {room} no longer exists"))
}

fn press_time_in(log: &std::path::Path, verb: &str, room: &str) -> Option<u64> {
    let needle = format!("ui {verb} room={room}");
    LogFile::from(log)
        .marker_times(&needle)
        .into_iter()
        .filter(|(_, line)| press_line_is_for(line, &needle))
        .map(|(ms, _)| ms)
        .next_back()
}

fn press_line_is_for(line: &str, needle: &str) -> bool {
    line.split_once(needle).is_some_and(|(_, after)| {
        !after.starts_with(|c: char| c.is_alphanumeric() || c == '-' || c == '_')
    })
}

#[cfg(test)]
mod tests {
    use super::press_line_is_for;

    #[test]
    fn press_line_matches_the_whole_room_name_only() {
        let needle = "ui join room=room-1";
        assert!(press_line_is_for(
            "T INFO discovery: ui join room=room-1",
            needle
        ));
        assert!(press_line_is_for(
            "T INFO discovery: ui join room=room-1 x",
            needle
        ));
        assert!(!press_line_is_for(
            "T INFO discovery: ui join room=room-12",
            needle
        ));
    }
}
