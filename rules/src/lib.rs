//! The rules of the game, with no screen, clock or randomness of their own:
//! whoever uses them passes in the time (ms) and a seed.

mod board;
pub mod local;
pub mod online;

use serde::{Deserialize, Serialize};

/// Shuffles the cards. Must come from a secure source.
pub type Seed = [u8; 32];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Mode {
    /// In turns on one board. A pair is a point and another go.
    Points,
    /// The whole board, against the clock.
    Time,
}
