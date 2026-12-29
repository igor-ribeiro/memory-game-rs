use getrandom::getrandom;
use rules::{local, Mode, Seed};
use std::{ops::Deref, rc::Rc};
use yew::Reducible;

use crate::theme::Theme;

pub enum Sound {
    Success,
    Error,
    Start,
}

#[derive(Clone, Debug, PartialEq, Eq, Copy)]
pub enum GameMode {
    SinglePlayer,
    MultiPlayer,
}

/// The rules' game with what only the app needs: a theme, a clock and randomness.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Game {
    pub theme: &'static Theme,
    rules: local::Game,
}

impl Game {
    /// For 1 to `local::MAX_PLAYERS` names.
    pub fn new(names: Vec<String>, mode: Mode, theme: &'static Theme) -> Self {
        Self {
            theme,
            rules: local::Game::new(names, mode, theme.pairs as usize, new_seed()),
        }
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
