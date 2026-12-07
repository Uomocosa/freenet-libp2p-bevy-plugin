use std::time::Duration;

use bevy::prelude::App;

#[must_use]
pub fn update_until(
    rounds: usize,
    settle: Duration,
    player: &mut App,
    spectator: &mut App,
    mut attempt: impl FnMut(usize, &mut App, &mut App) -> bool,
) -> bool {
    for round in 0..rounds {
        player.update();
        spectator.update();
        if attempt(round, player, spectator) {
            return true;
        }
        std::thread::sleep(settle);
    }
    false
}

// no test_usage necessary
