use std::path::Path;
use std::time::Duration;

use crate::e2e_starboard::{CanvasStatus, PreviewStatus, StreamStatus};
use bevy::input::mouse::MouseButton;
use bevy::math::Vec2;
use freenet_libp2p_bevy_plugin::lobby_room::testing::{LobbyTarget, LocatedNode};
use freenet_libp2p_bevy_plugin::testing::{CursorTarget, PointerPath, PointerSpeed};
use serde_json::{Value, json};

use super::{AppProcess, BrpNetwork, LobbyPeer, Stroke, poll_until};

const HAND_SPEED: f32 = 600.0;
const SCREEN_PREFIX: &str = "ui screen ";
const IN_ROOM_SUFFIX: &str = "-> InRoom";

/// One `starboard_e2e` process: the lobby actions plus painting and the canvas status.
pub struct StarboardPeer {
    lobby: LobbyPeer,
}

impl StarboardPeer {
    /// # Errors
    /// Returns an error if the peer does not start or does not answer over BRP.
    pub async fn launch(
        bin: &Path,
        name: &str,
        net: &BrpNetwork,
        window: (i32, i32),
    ) -> Result<Self, String> {
        let args = net.peer_args(name, window);
        let peer = AppProcess::try_from_launch(bin, &args, net.display_name()).await?;
        Ok(Self {
            lobby: LobbyPeer::new(name, peer, net.deadlines),
        })
    }

    /// Launches a peer that presents `token` instead of the run's shared token.
    ///
    /// # Errors
    /// Returns an error if the peer does not start or does not answer over BRP.
    pub async fn launch_with_token(
        bin: &Path,
        name: &str,
        net: &BrpNetwork,
        window: (i32, i32),
        token: &str,
    ) -> Result<Self, String> {
        let args = net.peer_args_with_token(name, window, token);
        let peer = AppProcess::try_from_launch(bin, &args, net.display_name()).await?;
        Ok(Self {
            lobby: LobbyPeer::new(name, peer, net.deadlines),
        })
    }

    /// # Errors
    /// Returns an error if the room cannot be created and joined.
    pub async fn create_room(&self, room: &str) -> Result<(), String> {
        self.lobby.create_room(room).await
    }

    /// # Errors
    /// Returns an error if the room is never listed.
    pub async fn wait_until_room_listed(&self, room: &str) -> Result<(), String> {
        self.lobby.wait_until_room_listed(room).await
    }

    /// # Errors
    /// Returns an error if the join succeeds, or no failure is recorded before the deadline.
    pub async fn join_room_expecting_failure(&self, room: &str) -> Result<String, String> {
        self.lobby.join_room_expecting_failure(room).await
    }

    /// # Errors
    /// Returns an error if the room is never listed or the join does not complete.
    pub async fn join_room(&self, room: &str) -> Result<(), String> {
        self.lobby.join_room(room).await
    }

    /// # Errors
    /// Returns an error if the remote member count never reaches `others`.
    pub async fn wait_until_room_has_other_members(&self, others: usize) -> Result<(), String> {
        self.lobby.wait_until_room_has_other_members(others).await
    }

    /// # Errors
    /// Returns an error if the remote member count never reaches `others` or more.
    pub async fn wait_until_room_has_at_least_other_members(
        &self,
        others: usize,
    ) -> Result<(), String> {
        self.lobby
            .wait_until_room_has_at_least_other_members(others)
            .await
    }

    /// # Errors
    /// Returns an error if the remote member count never drops to `others` or fewer.
    pub async fn wait_until_room_has_at_most_other_members(
        &self,
        others: usize,
    ) -> Result<(), String> {
        self.lobby
            .wait_until_room_has_at_most_other_members(others)
            .await
    }

    /// # Errors
    /// Returns an error if the room is still listed at the deadline.
    pub async fn wait_until_room_gone(&self, room: &str) -> Result<(), String> {
        self.lobby.wait_until_room_gone(room).await
    }

    /// Whether this peer's log so far contains `line`.
    #[must_use]
    pub fn log_contains(&self, line: &str) -> bool {
        self.lobby.peer().log_contains(line)
    }

    /// Polls until the app logs its move from any screen into the room screen, the point
    /// where the canvas accepts input; strokes sent while still joining are dropped.
    ///
    /// # Errors
    /// Returns an error if the app does not log the move before `deadline`.
    pub async fn wait_until_in_room(&self, deadline: Duration) -> Result<(), String> {
        poll_until(
            &format!("{}: in the room screen", self.name()),
            deadline,
            async || Ok::<bool, String>(logged_entering_in_room(&self.lobby.peer().log_text())),
            |in_room| *in_room,
        )
        .await
        .map(|_| ())
        .map_err(|error| self.lobby.peer().explain(&error))
    }

    /// # Errors
    /// Returns an error if the room is still listed at `deadline`.
    pub async fn wait_until_room_gone_within(
        &self,
        room: &str,
        deadline: Duration,
    ) -> Result<(), String> {
        self.lobby.wait_until_room_gone_within(room, deadline).await
    }

    /// # Errors
    /// Returns an error if the leave controls do not appear or the room stays joined.
    pub async fn leave_room(&self) -> Result<(), String> {
        self.lobby.leave_room().await
    }

    /// # Errors
    /// Returns an error if the app cannot be killed.
    pub fn kill(&mut self) -> Result<(), String> {
        self.lobby.kill()
    }

    /// # Errors
    /// Returns an error if any stroke cannot be painted.
    pub async fn paint_all(&self, strokes: &[Stroke]) -> Result<(), String> {
        for &stroke in strokes {
            self.paint(stroke).await?;
        }
        Ok(())
    }

    /// # Errors
    /// Returns an error if any stroke cannot be erased.
    pub async fn erase_all(&self, strokes: &[Stroke]) -> Result<(), String> {
        for &stroke in strokes {
            self.erase(stroke).await?;
        }
        Ok(())
    }

    /// # Errors
    /// Returns an error if the stroke cannot be mapped or the input does not finish.
    pub async fn paint(&self, stroke: Stroke) -> Result<(), String> {
        self.follow(MouseButton::Left, stroke)
            .await
            .map_err(|error| self.lobby.peer().explain(&error))
    }

    /// Erases with the right button, which `track_pointer` maps to erase.
    ///
    /// # Errors
    /// Returns an error if the stroke cannot be mapped or the input does not finish.
    pub async fn erase(&self, stroke: Stroke) -> Result<(), String> {
        self.follow(MouseButton::Right, stroke)
            .await
            .map_err(|error| self.lobby.peer().explain(&error))
    }

    async fn follow(&self, button: MouseButton, stroke: Stroke) -> Result<(), String> {
        let peer = self.lobby.peer();
        let points: Vec<Vec2> = peer
            .call("starboard/board_to_window", json!(stroke.0))
            .await?;
        let path = PointerPath {
            button,
            points,
            speed: PointerSpeed(HAND_SPEED),
        };
        peer.call::<Value>(
            "e2e/follow",
            serde_json::to_value(path).map_err(|e| e.to_string())?,
        )
        .await?;
        poll_until(
            &format!("{}: input delivered", self.name()),
            self.lobby.deadlines().action(),
            async || peer.call::<bool>("e2e/input_idle", Value::Null).await,
            |idle| *idle,
        )
        .await?;
        Ok(())
    }

    fn name(&self) -> &str {
        self.lobby.name()
    }

    /// Moves the pointer onto the lobby's room button and leaves it there, so the 300 ms hover
    /// preview selects `room` without joining it.
    ///
    /// # Errors
    /// Returns an error if the room is not listed or the pointer move is not delivered.
    pub async fn hover_room(&self, room: &str) -> Result<(), String> {
        let node = self.locate_room(room).await?;
        self.move_pointer(node.centre).await
    }

    /// Clicks the lobby's room button once, which streams `room` (a double click would join it).
    ///
    /// # Errors
    /// Returns an error if the room is not listed or the click is not delivered.
    pub async fn click_room(&self, room: &str) -> Result<(), String> {
        let node = self.locate_room(room).await?;
        self.click_pointer(node.centre).await
    }

    async fn locate_room(&self, room: &str) -> Result<LocatedNode, String> {
        let target = LobbyTarget::Room(room.to_string());
        poll_until(
            &format!("{}: room {room} on screen", self.name()),
            self.lobby.deadlines().action(),
            async || {
                self.lobby
                    .peer()
                    .call::<Option<LocatedNode>>("lobby/locate", json!(target.clone()))
                    .await
            },
            Option::is_some,
        )
        .await?
        .ok_or_else(|| format!("{}: room {room} not on screen", self.name()))
    }

    /// Clicks the stream panel's close control, which clears the streamed room.
    ///
    /// # Errors
    /// Returns an error if the close control never shows up or the click is not delivered.
    pub async fn close_stream(&self) -> Result<(), String> {
        let centre = poll_until(
            &format!("{}: stream close on screen", self.name()),
            self.lobby.deadlines().action(),
            async || {
                self.lobby
                    .peer()
                    .call::<Option<Vec2>>("starboard/stream_close_centre", Value::Null)
                    .await
            },
            Option::is_some,
        )
        .await?
        .ok_or_else(|| format!("{}: stream close not on screen", self.name()))?;
        self.click_pointer(centre).await
    }

    /// Moves the pointer to the window's top-left corner, away from every room button.
    ///
    /// # Errors
    /// Returns an error if the pointer move is not delivered.
    pub async fn unhover(&self) -> Result<(), String> {
        self.move_pointer(Vec2::new(2.0, 2.0)).await
    }

    /// Moves the in-room pointer onto `cell` and leaves it there, so the peer publishes its
    /// cursor without painting.
    ///
    /// # Errors
    /// Returns an error if the cell cannot be mapped or the pointer move is not delivered.
    pub async fn move_cursor_to_cell(&self, cell: (f32, f32)) -> Result<(), String> {
        let points: Vec<Vec2> = self
            .lobby
            .peer()
            .call("starboard/board_to_window", json!([cell]))
            .await?;
        let Some(point) = points.first().copied() else {
            return Err(format!(
                "{}: no window point for cell {cell:?}",
                self.name()
            ));
        };
        self.move_pointer(point).await
    }

    async fn move_pointer(&self, point: Vec2) -> Result<(), String> {
        let peer = self.lobby.peer();
        let cursor = CursorTarget {
            x: point.x,
            y: point.y,
            speed: PointerSpeed(HAND_SPEED),
        };
        peer.call::<Value>(
            "e2e/move_cursor",
            serde_json::to_value(cursor).map_err(|error| error.to_string())?,
        )
        .await?;
        poll_until(
            &format!("{}: pointer delivered", self.name()),
            self.lobby.deadlines().action(),
            async || peer.call::<bool>("e2e/input_idle", Value::Null).await,
            |idle| *idle,
        )
        .await?;
        Ok(())
    }

    async fn click_pointer(&self, point: Vec2) -> Result<(), String> {
        let peer = self.lobby.peer();
        let cursor = CursorTarget {
            x: point.x,
            y: point.y,
            speed: PointerSpeed(HAND_SPEED),
        };
        peer.call::<Value>(
            "e2e/click_at",
            serde_json::to_value(cursor).map_err(|error| error.to_string())?,
        )
        .await?;
        poll_until(
            &format!("{}: click delivered", self.name()),
            self.lobby.deadlines().action(),
            async || peer.call::<bool>("e2e/input_idle", Value::Null).await,
            |idle| *idle,
        )
        .await?;
        Ok(())
    }

    /// # Errors
    /// Returns an error if the room preview never shows `room` with its image.
    pub async fn wait_until_preview_shows_room(
        &self,
        room: &str,
        deadline: Duration,
    ) -> Result<PreviewStatus, String> {
        let wanted = room.to_string();
        let outcome = poll_until(
            &format!("{}: preview shows {room}", self.name()),
            deadline,
            async || self.preview_status().await,
            |status| status.is_showing_room(&wanted),
        )
        .await;
        outcome.map_err(|error| self.lobby.peer().explain(&error))
    }

    /// # Errors
    /// Returns an error if the preview is still selected or showing an image at `deadline`.
    pub async fn wait_until_preview_cleared(
        &self,
        deadline: Duration,
    ) -> Result<PreviewStatus, String> {
        let outcome = poll_until(
            &format!("{}: preview cleared", self.name()),
            deadline,
            async || self.preview_status().await,
            |status| status.selected_room.is_none() && !status.has_preview_image,
        )
        .await;
        outcome.map_err(|error| self.lobby.peer().explain(&error))
    }

    /// # Errors
    /// Returns an error if the request fails.
    pub async fn preview_status(&self) -> Result<PreviewStatus, String> {
        self.lobby
            .peer()
            .call("starboard/preview_status", Value::Null)
            .await
    }

    /// # Errors
    /// Returns an error if the stream never shows `room` with its image.
    pub async fn wait_until_stream_shows_room(
        &self,
        room: &str,
        deadline: Duration,
    ) -> Result<StreamStatus, String> {
        let wanted = room.to_string();
        let outcome = poll_until(
            &format!("{}: stream shows {room}", self.name()),
            deadline,
            async || self.stream_status().await,
            |status| status.is_showing_room(&wanted),
        )
        .await;
        outcome.map_err(|error| self.lobby.peer().explain(&error))
    }

    /// # Errors
    /// Returns an error if the stream is still showing a room at `deadline`.
    pub async fn wait_until_stream_cleared(
        &self,
        deadline: Duration,
    ) -> Result<StreamStatus, String> {
        let outcome = poll_until(
            &format!("{}: stream cleared", self.name()),
            deadline,
            async || self.stream_status().await,
            |status| status.streamed_room.is_none() && !status.has_stream_image,
        )
        .await;
        outcome.map_err(|error| self.lobby.peer().explain(&error))
    }

    /// # Errors
    /// Returns an error if the request fails.
    pub async fn stream_status(&self) -> Result<StreamStatus, String> {
        self.lobby
            .peer()
            .call("starboard/stream_status", Value::Null)
            .await
    }

    /// Polls until the in-room spectator count reaches `at_least`.
    ///
    /// # Errors
    /// Returns an error if the count never reaches `at_least` before `deadline`.
    pub async fn wait_until_spectators(
        &self,
        at_least: usize,
        deadline: Duration,
    ) -> Result<CanvasStatus, String> {
        let outcome = poll_until(
            &format!("{}: {at_least} spectators", self.name()),
            deadline,
            async || self.canvas_status().await,
            |status| status.spectators >= at_least,
        )
        .await;
        outcome.map_err(|error| self.lobby.peer().explain(&error))
    }

    /// Polls until the in-room spectator count returns to zero.
    ///
    /// # Errors
    /// Returns an error if the count never returns to zero before `deadline`.
    pub async fn wait_until_spectators_leave(
        &self,
        deadline: Duration,
    ) -> Result<CanvasStatus, String> {
        let outcome = poll_until(
            &format!("{}: spectators left", self.name()),
            deadline,
            async || self.canvas_status().await,
            |status| status.spectators == 0,
        )
        .await;
        outcome.map_err(|error| self.lobby.peer().explain(&error))
    }

    /// # Errors
    /// Returns an error if the canvas never gains a painted tile.
    pub async fn wait_until_canvas_has_content(
        &self,
        deadline: Duration,
    ) -> Result<CanvasStatus, String> {
        let outcome = poll_until(
            &format!("{}: canvas has content", self.name()),
            deadline,
            async || self.canvas_status().await,
            |status| status.painted_tiles > 0,
        )
        .await;
        outcome.map_err(|error| self.lobby.peer().explain(&error))
    }

    /// # Errors
    /// Returns an error if the canvas keeps changing for the whole deadline.
    pub async fn wait_until_canvas_stops_changing(
        &self,
        quiet: Duration,
    ) -> Result<CanvasStatus, String> {
        poll_until(
            &format!("{}: canvas stable for {quiet:?}", self.name()),
            self.lobby.deadlines().action(),
            async || self.canvas_status().await,
            |status| u128::from(status.stable_for_ms) >= quiet.as_millis(),
        )
        .await
    }

    /// # Errors
    /// Returns an error if the cell never gains a paint colour.
    pub async fn wait_until_cell_is_painted(&self, cell: (u16, u16)) -> Result<(), String> {
        poll_until(
            &format!("{}: cell {cell:?} painted", self.name()),
            self.lobby.deadlines().action(),
            async || self.cell_painted(cell).await,
            |painted| *painted,
        )
        .await
        .map(|_| ())
        .map_err(|error| self.lobby.peer().explain(&error))
    }

    async fn cell_painted(&self, cell: (u16, u16)) -> Result<bool, String> {
        self.lobby
            .peer()
            .call("starboard/cell_painted", json!(cell))
            .await
    }

    /// # Errors
    /// Returns an error if the request fails.
    pub async fn canvas_status(&self) -> Result<CanvasStatus, String> {
        self.lobby
            .peer()
            .call("starboard/status", Value::Null)
            .await
    }

    /// Names the peer, its last lobby status, and its filtered log tail, for failure messages.
    pub async fn describe(&self) -> String {
        self.lobby.describe().await
    }

    /// # Errors
    /// Returns an error if the app does not answer or does not exit cleanly.
    pub async fn exit(self) -> Result<(), String> {
        self.lobby.exit().await
    }
}

/// Whether `log` holds a `ui screen <from> -> InRoom` line: a joiner that finishes within one
/// tick goes straight from the lobby, skipping the joining screen.
fn logged_entering_in_room(log: &str) -> bool {
    log.lines().any(|line| {
        line.split_once(SCREEN_PREFIX).is_some_and(|(_, rest)| {
            rest.split_once(IN_ROOM_SUFFIX)
                .is_some_and(|(_, after)| !after.starts_with(|c: char| c.is_alphanumeric()))
        })
    })
}

#[cfg(test)]
mod tests {
    use super::logged_entering_in_room;

    #[test]
    fn entering_in_room_accepts_any_previous_screen() {
        assert!(logged_entering_in_room(
            "INFO ui screen JoiningRoom -> InRoom"
        ));
        assert!(logged_entering_in_room("INFO ui screen Lobby -> InRoom\n"));
        assert!(!logged_entering_in_room(
            "INFO ui screen Lobby -> JoiningRoom"
        ));
        assert!(!logged_entering_in_room("INFO ui screen InRoom -> Lobby"));
        assert!(!logged_entering_in_room("INFO other -> InRoom"));
    }
}
