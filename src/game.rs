use getrandom::getrandom;
use rules::{local, Mode, Seed};
use serde::{Deserialize, Serialize};
use std::{ops::Deref, rc::Rc};
use yew::Reducible;

use crate::{
    storage::load_record,
    theme::{Theme, THEMES},
};

/// The rules' game with what only the app needs: a theme, a clock and randomness.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Game {
    pub theme: &'static Theme,
    /// Playing alone: the record when the board was finished, before this game's own.
    pub old_record: Option<i64>,
    rules: local::Game,
}

/// A game as it is kept on this device.
#[derive(Serialize, Deserialize)]
struct Saved {
    version: u32,
    theme: String,
    old_record: Option<i64>,
    rules: local::Game,
}

impl Game {
    /// For 1 to `local::MAX_PLAYERS` names.
    pub fn new(names: Vec<String>, mode: Mode, theme: &'static Theme) -> Self {
        Self {
            theme,
            old_record: None,
            rules: local::Game::new(names, mode, theme.pairs as usize, new_seed()),
        }
    }

    pub fn to_saved(&self) -> Option<String> {
        serde_json::to_string(&Saved {
            version: local::VERSION,
            theme: self.theme.id.to_string(),
            old_record: self.old_record,
            rules: self.rules.clone(),
        })
        .ok()
    }

    /// `None`: damaged, from another version, or its theme is gone or has other cards.
    pub fn from_saved(saved: &str, now: i64) -> Option<Self> {
        let saved: Saved = serde_json::from_str(saved).ok()?;
        let theme = THEMES.iter().find(|theme| theme.id == saved.theme)?;
        if saved.version != local::VERSION {
            return None;
        }
        Some(Self {
            theme,
            old_record: saved.old_record,
            rules: saved.rules.resume(theme.pairs as usize, now)?,
        })
    }
}

impl Deref for Game {
    type Target = local::Game;

    fn deref(&self) -> &Self::Target {
        &self.rules
    }
}

impl Reducible for Game {
    type Action = local::Action;

    fn reduce(self: Rc<Self>, action: Self::Action) -> Rc<Self> {
        match self.rules.act(action, now(), new_seed()) {
            Some(rules) => Rc::new(Self {
                theme: self.theme,
                old_record: if rules.board_done && !self.board_done && rules.players.len() == 1 {
                    load_record(self.theme, rules.mode)
                } else {
                    self.old_record
                },
                rules,
            }),
            None => self,
        }
    }
}

pub fn now() -> i64 {
    js_sys::Date::now() as i64
}

fn new_seed() -> Seed {
    let mut seed = Seed::default();
    getrandom(&mut seed).expect("the browser has a random source");
    seed
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_saved_game_of_this_version_and_a_known_theme_comes_back() {
        let theme = &THEMES[0];
        let names = vec!["Ana".to_string(), "Léo".to_string()];
        let game = Game {
            theme,
            old_record: Some(9),
            rules: local::Game::new(names, Mode::Points, theme.pairs as usize, [7; 32]),
        };
        let saved = game.to_saved().unwrap();
        let read = |saved: &str| Game::from_saved(saved, 0);
        assert_eq!(read(&saved), Some(game));

        let version = format!("\"version\":{}", local::VERSION);
        assert_eq!(read(&saved.replace(&version, "\"version\":0")), None);
        assert_eq!(read(&saved.replace(theme.id, "gone")), None);
        assert_eq!(read(&saved[..saved.len() / 2]), None);
        assert_eq!(read(""), None);
    }
}
