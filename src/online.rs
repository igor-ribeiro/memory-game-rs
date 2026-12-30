//! Online rooms: `@ribeirolabs/multiplayer`'s client, for Yew.

use js_sys::{Function, Promise, JSON};
use rules::{
    online::{Action, PersonView, Setup, View, VERSION},
    Mode,
};
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use std::{cell::RefCell, ops::Deref, rc::Rc};
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;
use yew::prelude::*;

use crate::{text::Text, theme::Theme};

// Made by `make js`
#[wasm_bindgen(module = "/.js/multiplayer.js")]
extern "C" {
    #[wasm_bindgen(js_name = newRoom)]
    fn js_new_room(server: &str) -> Promise;
    #[wasm_bindgen(js_name = savedName)]
    fn js_saved_name(server: &str, code: &str) -> Option<String>;
    fn connect(options: &JsValue) -> Connection;

    #[derive(Clone)]
    type Connection;
    #[wasm_bindgen(method)]
    fn state(this: &Connection) -> JsValue;
    #[wasm_bindgen(method)]
    fn subscribe(this: &Connection, listener: &Function) -> Function;
    #[wasm_bindgen(method)]
    fn send(this: &Connection, action: &JsValue);
    #[wasm_bindgen(method)]
    fn remove(this: &Connection, seat: &str);
    #[wasm_bindgen(method)]
    fn leave(this: &Connection);
    #[wasm_bindgen(method)]
    fn retry(this: &Connection);
    #[wasm_bindgen(method)]
    fn close(this: &Connection);
}

/// Where the rooms are. `None`: this build has no online play, so show nothing about it.
pub fn server() -> Option<&'static str> {
    option_env!("ONLINE_SERVER").filter(|server| !server.is_empty())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(from = "RawProblem")]
pub enum Problem {
    /// Wrong code, or the room ended.
    NoRoom,
    Full,
    /// The creator removed this player.
    Removed,
    /// Opened in another tab. `retry` brings it here.
    Elsewhere,
    /// The page or the room is from another version: reload.
    OldVersion,
    /// Wait a minute.
    TooManyTries,
    NoSignal,
    NameTaken,
    TooFewPlayers,
    Other,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum RawProblem {
    Error(String),
    Refused { refused: String },
}

impl From<RawProblem> for Problem {
    fn from(raw: RawProblem) -> Self {
        let (RawProblem::Error(code) | RawProblem::Refused { refused: code }) = raw;
        match code.as_str() {
            "no-room" => Self::NoRoom,
            "full" => Self::Full,
            "removed" => Self::Removed,
            "elsewhere" => Self::Elsewhere,
            "old-version" => Self::OldVersion,
            "too-many-tries" => Self::TooManyTries,
            "no-signal" => Self::NoSignal,
            "name-taken" => Self::NameTaken,
            "too-few-players" => Self::TooFewPlayers,
            _ => Self::Other,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Link {
    #[default]
    Connecting,
    Open,
    /// No signal. It tries again by itself.
    Lost,
    /// Stopped. `problem` says why, `None` after `leave`.
    Closed,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Seat {
    pub id: String,
    pub name: String,
    pub connected: bool,
    pub watching: bool,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Info {
    /// This player's id.
    pub you: String,
    /// Who may start, remove and choose. Someone else while they have no signal.
    pub creator: Option<String>,
    pub seats: Vec<Seat>,
}

impl Info {
    pub fn is_creator(&self) -> bool {
        self.creator.as_ref() == Some(&self.you)
    }

    /// Plays on this device.
    pub fn is_here(&self, person: &PersonView) -> bool {
        person.device() == self.you
    }

    /// "Você", unless this device has several players to tell apart.
    pub fn name(&self, t: &Text, view: &View, person: &PersonView) -> String {
        let alone = view.people.iter().filter(|p| self.is_here(p)).count() == 1;
        if alone && self.is_here(person) {
            t.you.to_string()
        } else {
            person.name.clone()
        }
    }

    /// In a race, whoever shares a device is one team: "Ana e Léo".
    pub fn team(&self, t: &Text, view: &View, person: &PersonView) -> String {
        let team = view.people.iter().filter(|p| p.device() == person.id);
        match team.map(|p| p.name.as_str()).collect::<Vec<_>>()[..] {
            [_] | [] => self.name(t, view, person),
            ref names => t.names(names),
        }
    }
}

/// `info` and `view` are the last ones while the signal is lost.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RoomState {
    pub link: Link,
    #[serde(rename = "room")]
    pub info: Option<Info>,
    pub view: Option<View>,
    pub problem: Option<Problem>,
    /// The server's clock minus this device's, in ms.
    pub clock_offset: f64,
}

/// What `use_room` gives. Actions do nothing without signal.
#[derive(Clone)]
pub struct Room {
    state: UseStateHandle<RoomState>,
    connection: Rc<RefCell<Option<Connection>>>,
}

impl Deref for Room {
    type Target = RoomState;

    fn deref(&self) -> &RoomState {
        &self.state
    }
}

impl PartialEq for Room {
    fn eq(&self, other: &Self) -> bool {
        *self.state == *other.state && Rc::ptr_eq(&self.connection, &other.connection)
    }
}

impl Room {
    /// Creator, outside a match: what to play. Everyone sees it.
    pub fn setup(&self, mode: Mode, theme: &Theme) {
        self.send(Action::Setup(Setup {
            mode,
            theme: theme.id.to_string(),
            pairs: theme.pairs as usize,
        }));
    }

    /// Creator, outside a match.
    pub fn start(&self) {
        self.send(Action::Start);
    }

    /// Outside a match: ready to play, or for a rematch.
    pub fn ready(&self, ready: bool) {
        self.send(Action::Ready { ready });
    }

    /// The creator always is.
    pub fn is_ready(&self, person: &PersonView) -> bool {
        let creator = self.info.as_ref().and_then(|info| info.creator.as_ref());
        person.ready || creator.is_some_and(|id| id == person.device())
    }

    pub fn flip(&self, card: usize) {
        self.send(Action::Flip { card });
    }

    /// When `view.can_spy`: shows all the cards for a moment.
    pub fn spy(&self) {
        self.send(Action::Spy);
    }

    /// Creator, after a match: back to the lobby.
    pub fn again(&self) {
        self.send(Action::Again);
    }

    /// Creator only.
    pub fn remove(&self, id: &str) {
        self.with(|connection| connection.remove(id));
    }

    /// In the lobby: someone else plays on this device.
    pub fn add_local(&self, name: String) {
        self.send(Action::AddLocal { name });
    }

    /// In the lobby: whoever added them, or the creator.
    pub fn remove_local(&self, id: String) {
        self.send(Action::RemoveLocal { id });
    }

    pub fn leave(&self) {
        self.with(Connection::leave);
    }

    /// Now, also after it closed.
    pub fn retry(&self) {
        self.with(Connection::retry);
    }

    fn send(&self, action: Action) {
        self.with(|connection| connection.send(&to_js(&action)));
    }

    fn with(&self, run: impl FnOnce(&Connection)) {
        // Cloned out: the connection may call the listener before it returns
        let connection = self.connection.borrow().clone();
        if let Some(connection) = connection {
            run(&connection);
        }
    }
}

/// The new room's code.
pub async fn new_room() -> Result<String, Problem> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Answer {
        Made { code: String },
        Failed { error: Problem },
    }

    let server = server().ok_or(Problem::NoRoom)?;
    let answer = JsFuture::from(js_new_room(server)).await;
    match answer.map(|answer| from_js(&answer)) {
        Ok(Answer::Made { code }) => Ok(code),
        Ok(Answer::Failed { error }) => Err(error),
        Err(_) => Err(Problem::NoSignal),
    }
}

/// The name this device had in that room, in the last day.
pub fn saved_name(code: &str) -> Option<String> {
    js_saved_name(server()?, code)
}

/// Enters the room, and stays in it for as long as the component exists.
#[hook]
pub fn use_room(code: AttrValue, name: AttrValue) -> Room {
    let state = use_state(RoomState::default);
    let connection = use_mut_ref(|| None);

    {
        let state = state.setter();
        let connection = connection.clone();

        use_effect_with_deps(
            move |(code, name)| {
                let opened = connect(&to_js(&serde_json::json!({
                    "server": server().unwrap_or("/"),
                    "code": code.as_str(),
                    "name": name.as_str(),
                    "gameVersion": VERSION,
                })));

                let update = {
                    let opened = opened.clone();
                    move || state.set(from_js(&opened.state()))
                };
                update(); // it may have stopped at once
                let listener = Closure::<dyn Fn()>::new(update);
                let stop = opened.subscribe(listener.as_ref().unchecked_ref());

                *connection.borrow_mut() = Some(opened.clone());

                move || {
                    let _ = stop.call0(&JsValue::NULL);
                    opened.close();
                    drop(listener);
                }
            },
            (code, name),
        );
    }

    Room { state, connection }
}

fn to_js(value: &impl Serialize) -> JsValue {
    let text = serde_json::to_string(value).expect("plain data");
    JSON::parse(&text).expect("valid JSON")
}

fn from_js<T: DeserializeOwned>(value: &JsValue) -> T {
    let text = String::from(JSON::stringify(value).expect("plain data"));
    serde_json::from_str(&text).expect("the shape of this version")
}
