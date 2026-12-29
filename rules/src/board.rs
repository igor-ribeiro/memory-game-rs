use crate::Seed;
use rand::{rngs::StdRng, seq::SliceRandom, SeedableRng};
use serde::{Deserialize, Serialize};

/// How long a wrong pair stays up.
pub const MISS_MS: i64 = 600;
/// How long all cards are shown before the first flip.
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
    /// A card was turned, or all were shown.
    #[serde(default)]
    pub touched: bool,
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
            touched: false,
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
        self.touched = true;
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

    /// Shows every card for a moment, once and only before the first flip. False: too late.
    pub fn flash(&mut self, now: i64) -> bool {
        if self.touched {
            return false;
        }
        self.touched = true;
        self.flashing = true;
        self.hide_at = Some(now + FLASH_MS);
        true
    }

    pub fn is_flashing(&self) -> bool {
        self.flashing
    }

    pub fn hide(&mut self) {
        self.guess.clear();
        self.flashing = false;
        self.hide_at = None;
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
