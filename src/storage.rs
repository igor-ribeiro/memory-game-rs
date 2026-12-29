//! Names, records and the game being played, kept on this device. Without storage the game still works.

use rules::{local::MAX_PLAYERS, Mode};
use web_sys::{window, Storage};

use crate::{
    game::{now, Game},
    text::Lang,
    theme::Theme,
};

const NAMES: &str = "memory-game:names";
const GAME: &str = "memory-game:game";
const ONLINE_NAME: &str = "memory-game:online-name";
const LANGUAGE: &str = "memory-game:language";

fn storage() -> Option<Storage> {
    window()?.local_storage().ok()?
}

fn read(key: &str) -> Option<String> {
    storage()?.get_item(key).ok()?
}

fn write(key: &str, value: &str) {
    if let Some(storage) = storage() {
        let _ = storage.set_item(key, value);
    }
}

fn remove(key: &str) {
    if let Some(storage) = storage() {
        let _ = storage.remove_item(key);
    }
}

/// The local game this device was in. One that can't go on is dropped.
// ponytail: one for all tabs, the last to play wins. A key per tab if anyone plays in two.
pub fn load_game() -> Option<Game> {
    let game = Game::from_saved(&read(GAME)?, now());
    if game.is_none() {
        clear_game();
    }
    game
}

pub fn save_game(game: &Game) {
    if let Some(game) = game.to_saved() {
        write(GAME, &game);
    }
}

pub fn clear_game() {
    remove(GAME);
}

/// Two empty names when nothing was saved.
pub fn load_names() -> Vec<String> {
    let mut names: Vec<String> = read(NAMES)
        .unwrap_or_default()
        .lines()
        .take(MAX_PLAYERS)
        .map(str::to_string)
        .collect();
    names.resize(names.len().max(2), String::new());
    names
}

pub fn save_names(names: &[String]) {
    write(NAMES, &names.join("\n"));
}

pub fn load_online_name() -> String {
    read(ONLINE_NAME).unwrap_or_default()
}

pub fn save_online_name(name: &str) {
    write(ONLINE_NAME, name);
}

/// `None` until someone chooses.
pub fn load_lang() -> Option<Lang> {
    match read(LANGUAGE)?.as_str() {
        "pt" => Some(Lang::Pt),
        "en" => Some(Lang::En),
        _ => None,
    }
}

pub fn save_lang(lang: Lang) {
    let lang = match lang {
        Lang::Pt => "pt",
        Lang::En => "en",
    };
    write(LANGUAGE, lang);
}

/// The record depends on the number of pairs, so a theme that grows starts over.
fn record_key(theme: &Theme, mode: Mode) -> String {
    let mode = match mode {
        Mode::Points => "points",
        Mode::Time => "time",
    };
    format!("memory-game:record:{}:{}:{mode}", theme.id, theme.pairs)
}

/// Playing alone: the fewest attempts, or the fewest seconds.
pub fn load_record(theme: &Theme, mode: Mode) -> Option<i64> {
    read(&record_key(theme, mode))?.parse().ok()
}

pub fn save_record(theme: &Theme, mode: Mode, record: i64) {
    write(&record_key(theme, mode), &record.to_string());
}
