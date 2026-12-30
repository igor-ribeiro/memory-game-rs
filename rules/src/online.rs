//! A room of `@ribeirolabs/multiplayer`. `server/` runs it, the app draws its views.
//! Everything here travels or is saved as JSON.

use crate::{
    board::{deck, Board, Flip},
    Mode, Seed,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Raise it when a page and a server from before and after a change can't play together.
/// Rooms open at that moment end.
pub const VERSION: u32 = 4;
/// People in a room, those watching included. A device may bring several.
pub const MAX_PLAYERS: usize = 4;
/// So that everyone's race starts together, whatever their connection.
const COUNTDOWN_MS: i64 = 3000;
const PAIRS: std::ops::RangeInclusive<usize> = 2..=50;
const THEME_ID_MAX: usize = 40;
const NAME_MAX: usize = 12;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Phase {
    Lobby,
    Playing,
    Over,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Person {
    pub id: String,
    pub name: String,
    pub away: bool,
    pub playing: bool, // false: watching this match
    pub ready: bool,
    /// Whose device they play on. `None`: their own.
    pub with: Option<String>,
}

impl Person {
    /// The id of the seat they play from.
    fn device(&self) -> &str {
        self.with.as_deref().unwrap_or(&self.id)
    }
}

/// Points: one board, in turns. Time: a board for each device, all from the same deck,
/// and those who share a device are a team, under the id of its seat.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "mode", rename_all = "camelCase")]
pub enum Play {
    Points {
        board: Board,
        turn: Option<String>, // None: nobody is here
        points: BTreeMap<String, u32>,
        found_by: Vec<Option<String>>,
    },
    Time {
        boards: BTreeMap<String, Board>,
        starts_at: i64,
        finished: Option<Finish>, // the first one ends the race
    },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Finish {
    by: String,
    ms: i64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct State {
    phase: Phase,
    setup: Option<Setup>,  // for the next match
    played: Option<Setup>, // what is on the board
    people: Vec<Person>,   // in turn order
    deck: Vec<usize>,      // never leaves the server
    play: Option<Play>,
}

/// What the creator chose to play.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Setup {
    pub mode: Mode,
    pub theme: String,
    pub pairs: usize,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum Action {
    /// The creator, outside a match.
    Setup(Setup),
    /// The creator, outside a match.
    Start,
    Flip {
        card: usize,
    },
    /// Shows every card to every player for a moment, once in a match and before the first flip.
    /// In turns: whoever's turn it is. In a race: any player, and the clock runs on.
    Spy,
    /// Anyone, outside a match: ready to play, or for a rematch. Only shown, it blocks nothing.
    Ready {
        ready: bool,
    },
    /// The creator, after a match: to the lobby.
    Again,
    /// Anyone, in the lobby: someone else plays on this device.
    AddLocal {
        name: String,
    },
    /// In the lobby: whoever added them, or the creator.
    RemoveLocal {
        id: String,
    },
}

#[derive(Clone, Debug, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum SeatEvent {
    Joined { id: String, name: String },
    Away { id: String },
    Back { id: String },
    Left { id: String },
    Removed { id: String },
}

/// Who sent something, or whose view it is.
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Seat {
    pub id: String,
    pub is_creator: bool,
}

/// `Ignored`: nothing happened, so nothing is saved or sent.
#[derive(Debug, PartialEq)]
pub enum Outcome {
    Next(State),
    Refused(&'static str),
    Ignored,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PersonView {
    pub id: String,
    pub name: String,
    /// Left, or without signal for a minute. They can still come back.
    pub away: bool,
    /// `false`: watching this match.
    pub playing: bool,
    /// For the next match. The creator never says it: count them as ready.
    pub ready: bool,
    pub points: u32,
    pub pairs_found: usize,
    /// Time mode: the winner's time. The race ends there, so nobody else has one.
    pub finished_ms: Option<i64>,
    /// Whose device they play on. `None`: their own.
    /// In a race they are in that person's team, and not `playing` themselves.
    pub with: Option<String>,
}

impl PersonView {
    /// The id of the seat they play from.
    pub fn device(&self) -> &str {
        self.with.as_deref().unwrap_or(&self.id)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct View {
    pub phase: Phase,
    /// Chosen for the next match. `None` until the creator chooses.
    pub setup: Option<Setup>,
    /// What the cards on the board are from. `None` in the lobby.
    pub played: Option<Setup>,
    pub people: Vec<PersonView>, // in turn order
    /// Points mode: whose turn it is.
    pub turn: Option<String>,
    /// Time mode: when the race begins, on the server's clock.
    pub starts_at: Option<i64>,
    /// `None`: face down. In time mode, this player's own board.
    pub cards: Vec<Option<usize>>,
    pub found: Vec<bool>,
    /// Points mode: the id of who found each card, maybe of someone who left the room.
    /// All `None` in time mode.
    pub found_by: Vec<Option<String>>,
    /// This person may send `Spy`. In a race, only once it began.
    #[serde(default)]
    pub can_spy: bool,
    /// Ids, after the match. More than one is a draw.
    pub winners: Vec<String>,
}

impl State {
    pub fn new() -> Self {
        Self {
            phase: Phase::Lobby,
            setup: None,
            played: None,
            people: vec![],
            deck: vec![],
            play: None,
        }
    }

    pub fn in_lobby(&self) -> bool {
        self.phase == Phase::Lobby
    }

    /// For the room, which only knows who has a seat.
    pub fn players(&self) -> Vec<&Person> {
        let seated = self.people.iter().filter(|person| person.with.is_none());
        seated.filter(|person| person.playing).collect()
    }

    /// The seat whoever has the turn plays from.
    fn turn_device(&self) -> Option<&str> {
        let Some(Play::Points { turn, .. }) = &self.play else {
            return None;
        };
        let person = self.people.iter().find(|p| Some(&p.id) == turn.as_ref())?;
        Some(person.device())
    }

    pub fn act(&self, action: Action, from: &Seat, now: i64, seed: Seed) -> Outcome {
        let mut next = self.clone();
        match action {
            Action::Setup(setup) => {
                let valid = PAIRS.contains(&setup.pairs) && setup.theme.len() <= THEME_ID_MAX;
                if !from.is_creator || self.phase == Phase::Playing || !valid {
                    return Outcome::Ignored;
                }
                next.setup = Some(setup);
            }
            Action::Start => {
                if !from.is_creator || self.phase == Phase::Playing {
                    return Outcome::Ignored;
                }
                let Some(setup) = &self.setup else {
                    return Outcome::Ignored;
                };
                // On one device alone there is the local game
                let devices = self.people.iter().filter(|person| person.with.is_none());
                if devices.filter(|person| !person.away).count() < 2 {
                    return Outcome::Refused("too-few-players");
                }
                next.start(setup.clone(), now, seed);
            }
            Action::Flip { card } => {
                if self.phase != Phase::Playing || !next.flip(card, &from.id, now) {
                    return Outcome::Ignored;
                }
            }
            Action::Spy => {
                if !next.spy(&from.id, now) {
                    return Outcome::Ignored;
                }
            }
            Action::Ready { ready } => {
                let mut changed = false;
                for person in &mut next.people {
                    if person.device() == from.id && person.ready != ready {
                        person.ready = ready;
                        changed = true;
                    }
                }
                if self.phase == Phase::Playing || !changed {
                    return Outcome::Ignored;
                }
            }
            Action::Again => {
                if !from.is_creator || self.phase != Phase::Over {
                    return Outcome::Ignored;
                }
                next.to_lobby();
            }
            Action::AddLocal { name } => {
                let name = name.trim();
                let valid = (1..=NAME_MAX).contains(&name.chars().count());
                let host = self.people.iter().find(|person| person.id == from.id);
                let Some(host) = host.filter(|_| valid && self.in_lobby()) else {
                    return Outcome::Ignored;
                };
                if let Some(refused) = self.no_place_for(name) {
                    return refused;
                }
                let free = |id: &String| self.people.iter().all(|person| person.id != *id);
                let id = (1..).map(|n| format!("{}.{n}", from.id)).find(free);
                next.people.push(Person {
                    id: id.expect("few people"),
                    name: name.to_string(),
                    with: Some(from.id.clone()),
                    ..host.clone()
                });
            }
            Action::RemoveLocal { id } => {
                let may = |person: &Person| {
                    person.id == id
                        && person.with.is_some()
                        && (from.is_creator || person.device() == from.id)
                };
                if !self.in_lobby() || !self.people.iter().any(may) {
                    return Outcome::Ignored;
                }
                next.people.retain(|person| person.id != id);
            }
        }
        Outcome::Next(next)
    }

    fn no_place_for(&self, name: &str) -> Option<Outcome> {
        if self.people.len() >= MAX_PLAYERS {
            return Some(Outcome::Refused("full"));
        }
        let taken = self.people.iter().any(|person| person.name == name);
        taken.then_some(Outcome::Refused("name-taken"))
    }

    pub fn seat(&self, event: SeatEvent) -> Outcome {
        let mut next = self.clone();
        match event {
            SeatEvent::Joined { id, name } => {
                if let Some(refused) = self.no_place_for(&name) {
                    return refused;
                }
                let playing = self.in_lobby();
                next.people.push(Person {
                    id,
                    name,
                    away: false,
                    playing,
                    ready: false,
                    with: None,
                });
            }
            SeatEvent::Away { id } => next.set_away(&id, true),
            SeatEvent::Back { id } => next.set_away(&id, false),
            SeatEvent::Left { id } | SeatEvent::Removed { id } => {
                next.set_away(&id, true); // passes their turn on
                let left = |person: &Person| person.device() == id;
                match &mut next.play {
                    Some(Play::Points { points, .. }) => {
                        for person in next.people.iter().filter(|person| left(person)) {
                            points.remove(&person.id);
                        }
                    }
                    Some(Play::Time { boards, .. }) => {
                        boards.remove(&id);
                    }
                    None => {}
                }
                next.people.retain(|person| !left(person));
            }
        }
        let player_here = next.players().iter().any(|person| !person.away);
        let watching = |person: &Person| person.with.is_none() && !person.playing;
        if !player_here && next.people.iter().any(watching) {
            next.to_lobby(); // those watching would wait for nobody
        }
        Outcome::Next(next)
    }

    /// When the next wrong pair, or all cards, turn back.
    pub fn wake_at(&self) -> Option<i64> {
        self.boards().iter().filter_map(|board| board.hide_at).min()
    }

    pub fn wake(&self, now: i64) -> Self {
        let mut next = self.clone();
        let boards: Vec<&mut Board> = match &mut next.play {
            None => vec![],
            Some(Play::Points { board, .. }) => vec![board],
            Some(Play::Time { boards, .. }) => boards.values_mut().collect(),
        };
        for board in boards {
            if board.hide_at.is_some_and(|at| at <= now) {
                board.hide();
            }
        }
        next
    }

    /// All that this person may see. In a race: only their own cards.
    pub fn view(&self, to: &Seat) -> View {
        let board = match &self.play {
            Some(Play::Points { board, .. }) => Some(board),
            Some(Play::Time { boards, .. }) => boards.get(&to.id),
            None => None,
        };
        let people = self.people.iter().map(|person| {
            let id = &person.id;
            let (points, pairs_found, finished_ms) = match &self.play {
                Some(Play::Points { points, .. }) => {
                    let points = points.get(id).copied().unwrap_or(0);
                    (points, points as usize, None)
                }
                Some(Play::Time {
                    boards, finished, ..
                }) => {
                    let found = boards.get(id).map_or(0, Board::pairs_found);
                    let finish = finished.as_ref().filter(|finish| finish.by == *id);
                    (0, found, finish.map(|finish| finish.ms))
                }
                None => (0, 0, None),
            };
            let Person {
                id,
                name,
                away,
                playing,
                ready,
                with,
            } = person.clone();
            PersonView {
                id,
                name,
                away,
                playing,
                ready,
                points,
                pairs_found,
                finished_ms,
                with,
            }
        });
        View {
            phase: self.phase,
            setup: self.setup.clone(),
            played: self.played.clone(),
            people: people.collect(),
            turn: match &self.play {
                Some(Play::Points { turn, .. }) if self.phase == Phase::Playing => turn.clone(),
                _ => None,
            },
            starts_at: match &self.play {
                Some(Play::Time { starts_at, .. }) => Some(*starts_at),
                _ => None,
            },
            cards: board.map_or(vec![], |board| self.visible(board)),
            found: board.map_or(vec![], |board| board.found.clone()),
            found_by: match (&self.play, board) {
                (Some(Play::Points { found_by, .. }), _) => found_by.clone(),
                (_, Some(board)) => vec![None; board.found.len()],
                _ => vec![],
            },
            can_spy: self.can_spy(&to.id),
            winners: self.winners(),
        }
    }

    fn visible(&self, board: &Board) -> Vec<Option<usize>> {
        let cards = self.deck.iter().enumerate();
        cards
            .map(|(i, value)| board.is_up(i).then_some(*value))
            .collect()
    }

    fn boards(&self) -> Vec<&Board> {
        match &self.play {
            None => vec![],
            Some(Play::Points { board, .. }) => vec![board],
            Some(Play::Time { boards, .. }) => boards.values().collect(),
        }
    }

    fn start(&mut self, setup: Setup, now: i64, seed: Seed) {
        for person in &mut self.people {
            // Only a player can be away: the room says `Back` to nobody else.
            // Who is not here watches, and the room frees their place in a minute
            let in_a_team = setup.mode == Mode::Time && person.with.is_some();
            person.playing = !person.away && !in_a_team;
            person.away = false;
            person.ready = false;
        }
        self.phase = Phase::Playing;
        self.deck = deck(setup.pairs, seed);
        let board = Board::new(self.deck.len());
        let ids: Vec<String> = self
            .people
            .iter()
            .filter(|person| person.playing)
            .map(|person| person.id.clone())
            .collect();
        self.play = Some(match setup.mode {
            Mode::Points => Play::Points {
                found_by: vec![None; self.deck.len()],
                board,
                turn: ids.first().cloned(),
                points: ids.into_iter().map(|id| (id, 0)).collect(),
            },
            Mode::Time => Play::Time {
                boards: ids.into_iter().map(|id| (id, board.clone())).collect(),
                starts_at: now + COUNTDOWN_MS,
                finished: None,
            },
        });
        self.played = Some(setup);
    }

    /// Not whether a race began.
    fn can_spy(&self, id: &str) -> bool {
        let may = match &self.play {
            Some(Play::Points { .. }) => self.turn_device() == Some(id),
            Some(Play::Time { boards, .. }) => boards.contains_key(id),
            None => false,
        };
        may && self.phase == Phase::Playing && self.boards().iter().all(|board| !board.touched)
    }

    /// False when nothing happened.
    fn spy(&mut self, by: &str, now: i64) -> bool {
        if !self.can_spy(by) {
            return false;
        }
        match &mut self.play {
            Some(Play::Time { starts_at, .. }) if now < *starts_at => return false,
            Some(Play::Time { boards, .. }) => {
                boards.values_mut().for_each(|board| board.flash(now));
            }
            Some(Play::Points { board, .. }) => board.flash(now),
            None => {}
        }
        true
    }

    /// False when nothing happened.
    fn flip(&mut self, card: usize, by: &str, now: i64) -> bool {
        let has_turn = self.turn_device() == Some(by);
        match &mut self.play {
            None => false,
            Some(Play::Points {
                board,
                turn,
                points,
                found_by,
            }) => {
                let Some(player) = turn.clone().filter(|_| has_turn) else {
                    return false;
                };
                match board.flip(&self.deck, card, now) {
                    None => return false,
                    Some(Flip::First) => {}
                    // As offline: whoever finds a pair goes again
                    Some(Flip::Hit(pair)) => {
                        for card in pair {
                            found_by[card] = Some(player.clone());
                        }
                        *points.entry(player).or_default() += 1;
                        if board.is_done() {
                            self.phase = Phase::Over;
                        }
                    }
                    Some(Flip::Miss) => self.pass_turn(),
                }
                true
            }
            Some(Play::Time {
                boards,
                starts_at,
                finished,
            }) => {
                let Some(board) = boards.get_mut(by) else {
                    return false; // watching
                };
                if now < *starts_at || board.flip(&self.deck, card, now).is_none() {
                    return false;
                }
                let done = board.is_done();
                // Anyone's first card ends the time to spy, also if they leave
                boards.values_mut().for_each(|board| board.touched = true);
                if done {
                    *finished = Some(Finish {
                        by: by.to_string(),
                        ms: now - *starts_at,
                    });
                    self.phase = Phase::Over;
                }
                true
            }
        }
    }

    /// To the next player who is here.
    fn pass_turn(&mut self) {
        let Some(Play::Points { turn, .. }) = &mut self.play else {
            return;
        };
        let at = self
            .people
            .iter()
            .position(|person| Some(&person.id) == turn.as_ref());
        let start = at.map_or(0, |at| at + 1);
        let count = self.people.len();
        *turn = (0..count)
            .map(|i| &self.people[(start + i) % count])
            .find(|person| person.playing && !person.away)
            .map(|person| person.id.clone());
    }

    /// Everyone on that device.
    fn set_away(&mut self, id: &str, away: bool) {
        let had_turn = self.turn_device() == Some(id);
        for person in &mut self.people {
            if person.device() == id {
                person.away = away;
                person.ready = false;
            }
        }
        if let Some(Play::Points { board, turn, .. }) = &mut self.play {
            let stuck = if away { had_turn } else { turn.is_none() };
            if stuck {
                if !board.is_flashing() {
                    board.hide(); // the next player starts with two cards
                }
                self.pass_turn();
            }
        }
    }

    fn to_lobby(&mut self) {
        self.phase = Phase::Lobby;
        self.play = None;
        self.played = None;
        self.deck.clear();
        for person in &mut self.people {
            person.playing = true;
        }
    }

    fn winners(&self) -> Vec<String> {
        if self.phase != Phase::Over {
            return vec![];
        }
        match &self.play {
            None => vec![],
            Some(Play::Points { points, .. }) => {
                let best = points.values().max();
                points
                    .iter()
                    .filter(|(_, n)| Some(*n) == best)
                    .map(|(id, _)| id.clone())
                    .collect()
            }
            Some(Play::Time { finished, .. }) => {
                finished.iter().map(|finish| finish.by.clone()).collect()
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::{FLASH_MS, MISS_MS};

    const SEED: Seed = [7; 32];

    fn seat(id: &str) -> Seat {
        Seat {
            id: id.into(),
            is_creator: id == "1",
        }
    }
    fn next(outcome: Outcome) -> State {
        match outcome {
            Outcome::Next(state) => state,
            other => panic!("expected a new state, got {other:?}"),
        }
    }
    fn joined(state: &State, id: &str) -> State {
        next(state.seat(SeatEvent::Joined {
            id: id.into(),
            name: format!("name {id}"),
        }))
    }
    fn choose(state: &State, by: &str, mode: Mode, pairs: usize) -> Outcome {
        let theme = "animals".into();
        let setup = Setup { mode, theme, pairs };
        state.act(Action::Setup(setup), &seat(by), 0, SEED)
    }
    fn started(mode: Mode) -> State {
        let state = joined(&joined(&State::new(), "1"), "2");
        let state = next(choose(&state, "1", mode, 3));
        next(state.act(Action::Start, &seat("1"), 0, SEED))
    }
    fn flip(state: &State, by: &str, card: usize, now: i64) -> Outcome {
        state.act(Action::Flip { card }, &seat(by), now, SEED)
    }
    /// The two places of each value.
    fn pairs(state: &State) -> Vec<(usize, usize)> {
        (0..3)
            .map(|value| {
                let mut at = state.deck.iter().enumerate().filter(|(_, v)| **v == value);
                (at.next().unwrap().0, at.next().unwrap().0)
            })
            .collect()
    }
    fn solve(mut state: State, by: &str, now: i64) -> State {
        for (a, b) in pairs(&state) {
            state = next(flip(&state, by, a, now));
            state = next(flip(&state, by, b, now));
        }
        state
    }

    #[test]
    fn points_a_pair_scores_and_goes_again_a_miss_passes_the_turn() {
        let state = started(Mode::Points);
        let p = pairs(&state);
        assert_eq!(flip(&state, "2", 0, 0), Outcome::Ignored); // not their turn

        let state = next(flip(&next(flip(&state, "1", p[0].0, 0)), "1", p[0].1, 0));
        let view = state.view(&seat("2"));
        assert_eq!(
            (view.people[0].points, view.turn.as_deref()),
            (1, Some("1"))
        );

        let state = next(flip(&next(flip(&state, "1", p[1].0, 0)), "1", p[2].0, 0));
        assert_eq!(state.view(&seat("1")).turn.as_deref(), Some("2"));
        assert_eq!(state.wake_at(), Some(MISS_MS));
        let state = state.wake(MISS_MS);
        assert_eq!(state.wake_at(), None);
        assert_eq!(state.view(&seat("1")).cards.iter().flatten().count(), 2);
    }

    #[test]
    fn time_everyone_races_on_the_same_deck_without_seeing_the_others_cards() {
        let state = started(Mode::Time);
        assert_eq!(flip(&state, "1", 0, COUNTDOWN_MS - 1), Outcome::Ignored);

        let one = next(flip(&state, "1", 4, COUNTDOWN_MS));
        assert_eq!(one.view(&seat("2")).cards, vec![None; 6]);
        let both = next(flip(&one, "2", 4, COUNTDOWN_MS));
        assert_eq!(both.view(&seat("1")).cards, both.view(&seat("2")).cards);

        let state = solve(state, "2", COUNTDOWN_MS + 9000);
        assert_eq!(flip(&state, "1", 0, COUNTDOWN_MS + 9001), Outcome::Ignored);
        let view = state.view(&seat("1"));
        assert_eq!(
            (view.phase, view.winners),
            (Phase::Over, vec!["2".to_string()])
        );
        assert_eq!(view.people[0].finished_ms, None);
        assert_eq!(view.people[1].finished_ms, Some(9000));
    }

    #[test]
    fn nobody_waits_for_someone_who_is_gone() {
        let points = next(started(Mode::Points).seat(SeatEvent::Away { id: "1".into() }));
        assert_eq!(points.view(&seat("2")).turn.as_deref(), Some("2"));

        let race = next(started(Mode::Time).seat(SeatEvent::Removed { id: "2".into() }));
        let race = solve(race, "1", COUNTDOWN_MS + 5000);
        assert_eq!(race.phase, Phase::Over);
    }

    #[test]
    fn face_down_cards_and_the_deck_are_in_no_view() {
        for mode in [Mode::Points, Mode::Time] {
            let state = next(flip(&started(mode), "1", 0, COUNTDOWN_MS));
            for id in ["1", "2", "3"] {
                let view = state.view(&seat(id));
                assert!(view.cards.iter().skip(1).all(Option::is_none));
                assert!(!serde_json::to_string(&view).unwrap().contains("deck"));
            }
        }
    }

    #[test]
    fn the_creator_chooses_outside_a_match_and_everyone_sees_it() {
        let lobby = joined(&joined(&State::new(), "1"), "2");
        let start = |state: &State| state.act(Action::Start, &seat("1"), 0, SEED);
        assert_eq!(start(&lobby), Outcome::Ignored); // nothing chosen
        assert_eq!(choose(&lobby, "2", Mode::Time, 3), Outcome::Ignored);
        assert_eq!(choose(&lobby, "1", Mode::Time, 1000), Outcome::Ignored);

        let lobby = next(choose(&lobby, "1", Mode::Points, 3));
        assert_eq!(lobby.view(&seat("2")).setup.unwrap().theme, "animals");
        let playing = next(start(&lobby));
        assert_eq!(choose(&playing, "1", Mode::Time, 4), Outcome::Ignored);

        // A rematch, straight from the results
        let over = solve(playing, "1", 0);
        let chosen = next(choose(&over, "1", Mode::Time, 4));
        let view = chosen.view(&seat("2"));
        assert_eq!((view.played.unwrap().pairs, view.cards.len()), (3, 6));
        let again = next(start(&chosen)).view(&seat("2"));
        assert_eq!((again.phase, again.cards.len()), (Phase::Playing, 8));
        assert!(again.winners.is_empty());
    }

    #[test]
    fn ready_is_for_the_next_match_and_lasts_until_it_starts() {
        let lobby = joined(&joined(&State::new(), "1"), "2");
        let ready = |state: &State, ready| state.act(Action::Ready { ready }, &seat("2"), 0, SEED);
        let shown = |state: &State| state.view(&seat("1")).people[1].ready;
        assert!(!shown(&lobby));
        assert_eq!(ready(&lobby, false), Outcome::Ignored);

        let lobby = next(ready(&lobby, true));
        let lobby = next(choose(&lobby, "1", Mode::Points, 3));
        assert!(shown(&lobby), "another theme doesn't clear it");
        assert!(!shown(&next(ready(&lobby, false))));

        let playing = next(lobby.act(Action::Start, &seat("1"), 0, SEED));
        assert!(!shown(&playing));
        assert_eq!(ready(&playing, true), Outcome::Ignored);

        // For a rematch. Whoever leaves the results stays in them, with their score
        let over = next(ready(&solve(playing, "1", 0), true));
        assert!(shown(&over));
        let left = next(over.seat(SeatEvent::Away { id: "2".into() }));
        let person = left.view(&seat("1")).people.remove(1);
        assert_eq!(
            (person.away, person.ready, left.phase),
            (true, false, Phase::Over)
        );
    }

    #[test]
    fn who_is_away_at_the_start_watches_and_plays_the_next_match() {
        let three = joined(&joined(&joined(&State::new(), "1"), "2"), "3");
        let start = |state: &State| next(state.act(Action::Start, &seat("1"), 0, SEED));
        let state = solve(start(&next(choose(&three, "1", Mode::Points, 3))), "1", 0);
        let state = start(&next(state.seat(SeatEvent::Away { id: "3".into() })));
        let person = |state: &State| state.view(&seat("1")).people.remove(2);
        assert_eq!(
            (person(&state).playing, person(&state).away),
            (false, false)
        );

        let state = start(&solve(state, "1", 0));
        assert!(person(&state).playing);
    }

    #[test]
    fn points_everyone_sees_who_found_each_card() {
        let mut state = started(Mode::Points);
        let [(a, b), (c, d), (e, f)] = pairs(&state)[..] else {
            panic!()
        };
        for (by, card) in [("1", a), ("1", b), ("1", c), ("1", e), ("2", d), ("2", c)] {
            state = next(flip(&state, by, card, 0));
        }
        let mut expected = vec![None; 6];
        for (id, cards) in [("1", [a, b]), ("2", [c, d])] {
            for card in cards {
                expected[card] = Some(id.to_string());
            }
        }
        for id in ["1", "2"] {
            assert_eq!(state.view(&seat(id)).found_by, expected);
        }
        // Whoever leaves keeps theirs, and a rematch starts without any
        let state = next(state.seat(SeatEvent::Left { id: "1".into() }));
        assert_eq!(state.view(&seat("2")).found_by, expected);
        let state = joined(&state, "3");
        let state = next(flip(&next(flip(&state, "2", e, 0)), "2", f, 0));
        let state = next(state.act(Action::Start, &seat("1"), 0, SEED));
        assert_eq!(state.view(&seat("2")).found_by, vec![None; 6]);

        let race = solve(started(Mode::Time), "1", COUNTDOWN_MS);
        assert_eq!(race.view(&seat("1")).found_by, vec![None; 6]);
    }

    fn spy(state: &State, by: &str, now: i64) -> Outcome {
        state.act(Action::Spy, &seat(by), now, SEED)
    }
    fn can_spy(state: &State) -> [bool; 2] {
        ["1", "2"].map(|id| state.view(&seat(id)).can_spy)
    }
    /// How many cards each one sees.
    fn seen(state: &State) -> [usize; 2] {
        ["1", "2"].map(|id| state.view(&seat(id)).cards.iter().flatten().count())
    }

    #[test]
    fn points_spying_shows_everyone_the_same_once() {
        let state = started(Mode::Points);
        assert_eq!(can_spy(&state), [true, false]);
        assert_eq!(spy(&state, "2", 0), Outcome::Ignored);

        let spying = next(spy(&state, "1", 100));
        assert_eq!((seen(&spying), can_spy(&spying)), ([6, 6], [false; 2]));
        assert_eq!(spying.wake_at(), Some(100 + FLASH_MS));
        assert_eq!(flip(&spying, "1", 0, 200), Outcome::Ignored);
        assert_eq!(spy(&spying, "1", 200), Outcome::Ignored);

        // Leaving and coming back neither ends it nor makes it longer
        let away = next(spying.seat(SeatEvent::Away { id: "1".into() }));
        assert_eq!(spy(&away, "2", 200), Outcome::Ignored);
        let back = next(away.seat(SeatEvent::Back { id: "1".into() }));
        assert_eq!((seen(&back), back.wake_at()), ([6, 6], spying.wake_at()));

        assert_eq!(seen(&spying.wake(99 + FLASH_MS)), [6, 6]);
        let hidden = spying.wake(100 + FLASH_MS);
        assert_eq!((seen(&hidden), can_spy(&hidden)), ([0, 0], [false; 2]));
        assert_eq!(spy(&hidden, "1", 9000), Outcome::Ignored);
        assert_eq!(seen(&next(flip(&hidden, "1", 0, 9000))), [1, 1]);

        // A rematch is another match
        let over = solve(hidden, "1", 9000);
        assert_eq!(can_spy(&over), [false; 2]);
        assert_eq!(spy(&over, "1", 9000), Outcome::Ignored);
        let again = next(over.act(Action::Start, &seat("1"), 9000, SEED));
        assert_eq!(can_spy(&again), [true, false]);
    }

    #[test]
    fn points_the_first_card_ends_the_time_to_spy() {
        let state = started(Mode::Points);
        let one = next(flip(&state, "1", pairs(&state)[0].0, 0));
        assert_eq!(can_spy(&one), [false; 2]);
        assert_eq!(spy(&one, "1", 0), Outcome::Ignored);
        // For the next player too
        let missed = next(flip(&one, "1", pairs(&state)[1].0, 0)).wake(MISS_MS);
        assert_eq!((can_spy(&missed), seen(&missed)), ([false; 2], [0, 0]));
        assert_eq!(spy(&missed, "2", 9000), Outcome::Ignored);

        // Whoever leaves before a card leaves the chance to the next
        let left = next(state.seat(SeatEvent::Left { id: "1".into() }));
        assert!(left.view(&seat("2")).can_spy);
    }

    #[test]
    fn time_one_player_spies_for_everyone_before_the_first_card() {
        let begin = COUNTDOWN_MS;
        let state = started(Mode::Time);
        assert_eq!(spy(&state, "1", begin - 1), Outcome::Ignored);
        assert_eq!(can_spy(&state), [true; 2]);

        let spying = next(spy(&state, "2", begin + 10));
        assert_eq!((seen(&spying), can_spy(&spying)), ([6, 6], [false; 2]));
        assert_eq!(spy(&spying, "1", begin + 10), Outcome::Ignored);
        for id in ["1", "2"] {
            assert_eq!(flip(&spying, id, 0, begin + 20), Outcome::Ignored);
        }
        assert_eq!(seen(&spying.wake(begin + 9 + FLASH_MS)), [6, 6]);
        let after = spying.wake(begin + 10 + FLASH_MS);
        assert_eq!((seen(&after), after.wake_at()), ([0, 0], None));
        assert_eq!(spy(&after, "1", 9000), Outcome::Ignored);

        // The clock ran on
        let over = solve(after, "2", begin + 5000);
        assert_eq!(over.view(&seat("2")).people[1].finished_ms, Some(5000));

        // Anyone's first card ends it for all, also if they leave
        let flipped = next(flip(&joined(&state, "3"), "2", 0, begin));
        assert_eq!(can_spy(&flipped), [false; 2]);
        assert_eq!(spy(&flipped, "1", begin), Outcome::Ignored);
        let left = next(flipped.seat(SeatEvent::Left { id: "2".into() }));
        assert_eq!(spy(&left, "1", begin), Outcome::Ignored);

        // Who came in later watches
        assert_eq!(spy(&joined(&state, "3"), "3", begin), Outcome::Ignored);
    }

    #[test]
    fn a_match_from_before_spying_goes_on() {
        let without = |mut text: String, fields: &[&str]| {
            for field in fields {
                let field = format!(",\"{field}\":false");
                assert!(text.contains(&field), "{field}");
                text = text.replace(&field, "");
            }
            text
        };
        let state = started(Mode::Points);
        let old = without(
            serde_json::to_string(&state).unwrap(),
            &["flashing", "touched"],
        );
        assert_eq!(serde_json::from_str::<State>(&old).unwrap(), state);

        let view = state.view(&seat("2"));
        let old = without(serde_json::to_string(&view).unwrap(), &["canSpy"]);
        assert_eq!(serde_json::from_str::<View>(&old).unwrap(), view);
    }

    #[test]
    fn a_card_that_does_not_exist_is_ignored() {
        assert_eq!(flip(&started(Mode::Points), "1", 999, 0), Outcome::Ignored);
    }

    fn add(state: &State, by: &str, name: &str) -> Outcome {
        let name = name.into();
        state.act(Action::AddLocal { name }, &seat(by), 0, SEED)
    }
    /// "1" and "1.1" on one device, "2" on another.
    fn started_with_local(mode: Mode) -> State {
        let state = joined(&joined(&State::new(), "1"), "2");
        let state = next(add(&state, "1", " Leo "));
        let state = next(choose(&state, "1", mode, 3));
        next(state.act(Action::Start, &seat("1"), 0, SEED))
    }

    #[test]
    fn points_two_on_one_device_have_a_turn_and_a_score_each() {
        let mut state = started_with_local(Mode::Points);
        let p = pairs(&state);
        let turn = |state: &State| state.view(&seat("1")).turn.unwrap();
        // Each one misses, and the turn goes around the two devices
        for (device, player) in [("1", "1"), ("2", "2"), ("1", "1.1"), ("1", "1")] {
            assert_eq!(turn(&state), player);
            let other = if device == "1" { "2" } else { "1" };
            assert_eq!(flip(&state, other, p[0].0, 0), Outcome::Ignored);
            state = next(flip(&state, device, p[0].0, 0));
            state = next(flip(&state, device, p[1].0, 0)).wake(MISS_MS);
        }
        state = next(flip(&state, "2", p[0].0, 0));
        state = next(flip(&state, "2", p[1].0, 0)).wake(MISS_MS);
        let over = solve(state, "1", 0);
        let view = over.view(&seat("2"));
        assert_eq!(view.winners, ["1.1"]);
        assert_eq!(view.people[2].points, 3);
        assert_eq!(view.found_by, vec![Some("1.1".to_string()); 6]);
    }

    #[test]
    fn those_on_one_device_come_and_go_together() {
        let state = started_with_local(Mode::Points);
        let away = next(state.seat(SeatEvent::Away { id: "1".into() }));
        let gone = |state: &State| state.people.iter().map(|p| p.away).collect::<Vec<_>>();
        assert_eq!(gone(&away), [true, false, true]);
        assert_eq!(away.view(&seat("1")).turn.as_deref(), Some("2"));
        let p = pairs(&away);
        let missed = next(flip(&next(flip(&away, "2", p[0].0, 0)), "2", p[1].0, 0));
        assert_eq!(missed.view(&seat("1")).turn.as_deref(), Some("2"));
        let back = next(missed.seat(SeatEvent::Back { id: "1".into() }));
        assert_eq!(gone(&back), [false; 3]);

        let left = next(back.seat(SeatEvent::Left { id: "1".into() }));
        assert_eq!(left.people.len(), 1);
        assert_eq!(solve(left.wake(MISS_MS), "2", 0).winners(), ["2"]);
        assert_eq!(state.players().len(), 2, "the room only knows its seats");
    }

    #[test]
    fn time_those_on_one_device_are_a_team() {
        let state = started_with_local(Mode::Time);
        let playing = |state: &State| state.people.iter().map(|p| p.playing).collect::<Vec<_>>();
        assert_eq!(playing(&state), [true, true, false]);
        // Without signal, the others in their team are not taken for people waiting to play
        let mut alone = next(state.seat(SeatEvent::Away { id: "1".into() }));
        alone = next(alone.seat(SeatEvent::Away { id: "2".into() }));
        assert_eq!(alone.phase, Phase::Playing);

        let over = solve(state, "1", COUNTDOWN_MS);
        assert_eq!(over.winners(), ["1"]);
        let again = next(choose(&over, "1", Mode::Points, 3));
        let again = next(again.act(Action::Start, &seat("1"), 0, SEED));
        assert_eq!(playing(&again), [true; 3]);
    }

    #[test]
    fn adding_and_removing_someone_on_this_device() {
        let one = joined(&State::new(), "1");
        let with = next(add(&one, "1", "Leo"));
        let with = next(choose(&with, "1", Mode::Points, 3));
        let start = |state: &State| state.act(Action::Start, &seat("1"), 0, SEED);
        assert_eq!(start(&with), Outcome::Refused("too-few-players")); // one device
        assert_eq!(add(&with, "1", "Leo"), Outcome::Refused("name-taken"));
        for name in ["", "  ", "1234567890123"] {
            assert_eq!(add(&with, "1", name), Outcome::Ignored);
        }

        let three = joined(&with, "2");
        let ready = three.act(Action::Ready { ready: true }, &seat("2"), 0, SEED);
        let full = next(add(&next(ready), "2", "Eva"));
        assert!(full.people[3].ready, "as whose device it is");
        assert_eq!(add(&full, "1", "Rui"), Outcome::Refused("full"));
        let fifth = SeatEvent::Joined {
            id: "3".into(),
            name: "Rui".into(),
        };
        assert_eq!(full.seat(fifth), Outcome::Refused("full"));

        let remove = |id: &str, by: &str| {
            let id = id.into();
            full.act(Action::RemoveLocal { id }, &seat(by), 0, SEED)
        };
        assert_eq!(remove("1.1", "2"), Outcome::Ignored); // not theirs
        assert_eq!(remove("2", "1"), Outcome::Ignored); // has a seat
        assert_eq!(next(remove("2.1", "2")).people.len(), 3);
        assert_eq!(next(remove("2.1", "1")).people.len(), 3); // the creator

        let playing = next(start(&full));
        assert_eq!(add(&playing, "1", "Rui"), Outcome::Ignored);
    }
}
