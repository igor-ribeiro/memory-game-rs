//! A room of `@ribeirolabs/multiplayer`. Not used by the app yet.
//! Everything here travels or is saved as JSON.

use crate::{
    board::{deck, Board, Flip},
    Mode, Seed,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// So that everyone's race starts together, whatever their connection.
const COUNTDOWN_MS: i64 = 3000;
const PAIRS: std::ops::RangeInclusive<usize> = 2..=50;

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
}

/// Points: one board, in turns. Time: a board each, all from the same deck.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "mode", rename_all = "camelCase")]
pub enum Play {
    Points {
        board: Board,
        turn: Option<String>, // None: nobody is here
        points: BTreeMap<String, u32>,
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
    people: Vec<Person>, // in turn order
    deck: Vec<usize>,    // never leaves the server
    play: Option<Play>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum Action {
    Start { mode: Mode, pairs: usize },
    Flip { card: usize },
    Again,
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

#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PersonView {
    id: String,
    name: String,
    away: bool,
    playing: bool,
    points: u32,
    pairs_found: usize,
    finished_ms: Option<i64>,
}

#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct View {
    phase: Phase,
    mode: Option<Mode>,
    people: Vec<PersonView>,
    turn: Option<String>,
    starts_at: Option<i64>,
    cards: Vec<Option<usize>>, // None: face down
    found: Vec<bool>,
    winners: Vec<String>, // more than one: a draw
}

impl State {
    pub fn new() -> Self {
        Self {
            phase: Phase::Lobby,
            people: vec![],
            deck: vec![],
            play: None,
        }
    }

    pub fn in_lobby(&self) -> bool {
        self.phase == Phase::Lobby
    }

    pub fn players(&self) -> Vec<&Person> {
        self.people.iter().filter(|person| person.playing).collect()
    }

    pub fn act(&self, action: Action, from: &Seat, now: i64, seed: Seed) -> Outcome {
        let mut next = self.clone();
        match action {
            Action::Start { mode, pairs } => {
                if !from.is_creator || self.phase != Phase::Lobby || !PAIRS.contains(&pairs) {
                    return Outcome::Ignored;
                }
                if self.people.iter().filter(|person| !person.away).count() < 2 {
                    return Outcome::Refused("too-few-players");
                }
                next.start(mode, pairs, now, seed);
            }
            Action::Flip { card } => {
                if self.phase != Phase::Playing || !next.flip(card, &from.id, now) {
                    return Outcome::Ignored;
                }
            }
            Action::Again => {
                if !from.is_creator || self.phase != Phase::Over {
                    return Outcome::Ignored;
                }
                next.to_lobby();
            }
        }
        Outcome::Next(next)
    }

    pub fn seat(&self, event: SeatEvent) -> Outcome {
        let mut next = self.clone();
        match event {
            SeatEvent::Joined { id, name } => {
                if self.people.iter().any(|person| person.name == name) {
                    return Outcome::Refused("name-taken");
                }
                let playing = self.in_lobby();
                next.people.push(Person {
                    id,
                    name,
                    away: false,
                    playing,
                });
            }
            SeatEvent::Away { id } => next.set_away(&id, true),
            SeatEvent::Back { id } => next.set_away(&id, false),
            SeatEvent::Left { id } | SeatEvent::Removed { id } => {
                next.set_away(&id, true); // passes their turn on
                next.people.retain(|person| person.id != id);
                match &mut next.play {
                    Some(Play::Points { points, .. }) => {
                        points.remove(&id);
                    }
                    Some(Play::Time { boards, .. }) => {
                        boards.remove(&id);
                    }
                    None => {}
                }
            }
        }
        let player_here = next
            .people
            .iter()
            .any(|person| person.playing && !person.away);
        if !player_here && next.people.iter().any(|person| !person.playing) {
            next.to_lobby(); // those watching would wait for nobody
        }
        Outcome::Next(next)
    }

    /// When the next wrong pair turns back.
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
            } = person.clone();
            PersonView {
                id,
                name,
                away,
                playing,
                points,
                pairs_found,
                finished_ms,
            }
        });
        View {
            phase: self.phase,
            mode: self.play.as_ref().map(|play| match play {
                Play::Points { .. } => Mode::Points,
                Play::Time { .. } => Mode::Time,
            }),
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

    fn start(&mut self, mode: Mode, pairs: usize, now: i64, seed: Seed) {
        for person in &mut self.people {
            person.playing = !person.away;
        }
        self.phase = Phase::Playing;
        self.deck = deck(pairs, seed);
        let board = Board::new(self.deck.len());
        let ids: Vec<String> = self
            .players()
            .iter()
            .map(|person| person.id.clone())
            .collect();
        self.play = Some(match mode {
            Mode::Points => Play::Points {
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
    }

    /// False when nothing happened.
    fn flip(&mut self, card: usize, by: &str, now: i64) -> bool {
        match &mut self.play {
            None => false,
            Some(Play::Points {
                board,
                turn,
                points,
            }) => {
                if turn.as_deref() != Some(by) {
                    return false;
                }
                match board.flip(&self.deck, card, now) {
                    None => return false,
                    Some(Flip::First) => {}
                    // As offline: whoever finds a pair goes again
                    Some(Flip::Hit) => {
                        *points.entry(by.to_string()).or_default() += 1;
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
                if board.is_done() {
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

    fn set_away(&mut self, id: &str, away: bool) {
        for person in &mut self.people {
            if person.id == id {
                person.away = away;
            }
        }
        if let Some(Play::Points { board, turn, .. }) = &mut self.play {
            let stuck = if away {
                turn.as_deref() == Some(id)
            } else {
                turn.is_none()
            };
            if stuck {
                board.hide(); // the next player starts with two cards
                self.pass_turn();
            }
        }
    }

    fn to_lobby(&mut self) {
        self.phase = Phase::Lobby;
        self.play = None;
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
    use crate::board::MISS_MS;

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
    fn started(mode: Mode) -> State {
        let state = joined(&joined(&State::new(), "1"), "2");
        next(state.act(Action::Start { mode, pairs: 3 }, &seat("1"), 0, SEED))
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
    fn a_card_that_does_not_exist_is_ignored() {
        assert_eq!(flip(&started(Mode::Points), "1", 999, 0), Outcome::Ignored);
    }
}
