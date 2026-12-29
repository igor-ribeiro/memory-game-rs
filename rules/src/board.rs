use crate::Seed;
use rand::{rngs::StdRng, seq::SliceRandom, SeedableRng};
use serde::{Deserialize, Serialize};

/// How long a wrong pair stays up.
pub const MISS_MS: i64 = 600;
/// How long all cards are shown when someone spies.
pub const FLASH_MS: i64 = 3000;

/// The value at each position. Every value is there twice.
pub fn deck(pairs: usize, seed: Seed) -> Vec<usize> {
    let mut deck: Vec<usize> = (0..pairs).flat_map(|value| [value, value]).collect();
    deck.shuffle(&mut StdRng::from_seed(seed));
    deck
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Board {
    pub found: Vec<bool>,
    guess: Vec<usize>, // up to two cards face up, not found
    /// When a wrong pair, or all cards, turn back.
    pub hide_at: Option<i64>,
    #[serde(default)]
    flashing: bool, // all cards are up
    #[serde(default)]
    spied: bool, // `flash` was used
}

pub enum Flip {
    First,
    /// The pair.
    Hit([usize; 2]),
    Miss,
}

impl Board {
    pub fn new(cards: usize) -> Self {
        Self {
            found: vec![false; cards],
            guess: vec![],
            hide_at: None,
            flashing: false,
            spied: false,
        }
    }

    /// `None`: that card can't be turned.
    pub fn flip(&mut self, deck: &[usize], card: usize, now: i64) -> Option<Flip> {
        if self.flashing || *self.found.get(card)? || self.guess.contains(&card) {
            return None;
        }
        if self.guess.len() == 2 {
            self.hide(); // no need to wait for the wrong pair
        }
        self.guess.push(card);
        let [first, second] = self.guess[..] else {
            return Some(Flip::First);
        };
        if deck[first] != deck[second] {
            self.hide_at = Some(now + MISS_MS);
            return Some(Flip::Miss);
        }
        self.found[first] = true;
        self.found[second] = true;
        self.guess.clear();
        Some(Flip::Hit([first, second]))
    }

    /// Once, and only until the first pair.
    pub fn can_flash(&self) -> bool {
        !self.spied && self.pairs_found() == 0
    }

    /// Shows every card for a moment. A first card stays up after it, a wrong pair does not.
    pub fn flash(&mut self, now: i64) {
        if self.guess.len() == 2 {
            self.guess.clear();
        }
        self.spied = true;
        self.flashing = true;
        self.hide_at = Some(now + FLASH_MS);
    }

    /// What `hide_at` was for.
    pub fn hide(&mut self) {
        if !self.flashing {
            self.guess.clear();
        }
        self.flashing = false;
        self.hide_at = None;
    }

    /// For another player to start with two cards. All cards stay up for as long as they had to.
    pub fn drop_guess(&mut self) {
        self.guess.clear();
        if !self.flashing {
            self.hide_at = None;
        }
    }

    /// Whether these are cards that `flip` can go on with.
    pub fn fits(&self, cards: usize) -> bool {
        self.found.len() == cards
            && self.guess.len() <= 2
            && (!self.flashing || self.hide_at.is_some())
            && self
                .guess
                .iter()
                .all(|card| self.found.get(*card) == Some(&false))
    }

    pub fn is_up(&self, card: usize) -> bool {
        self.flashing || self.found[card] || self.guess.contains(&card)
    }

    pub fn is_done(&self) -> bool {
        self.found.iter().all(|found| *found)
    }

    pub fn pairs_found(&self) -> usize {
        self.found.iter().filter(|found| **found).count() / 2
    }
}
