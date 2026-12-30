//! Tells `effects.js` what happened in a game, by comparing what is on the board
//! before and after. So it is the same for a tap here and for a move from the server.

use rules::online::{Phase, View};
use wasm_bindgen::prelude::*;
use yew::prelude::*;

use crate::text::{use_text, Text};

mod js {
    use super::*;

    #[wasm_bindgen(module = "/src/effects.js")]
    extern "C" {
        pub fn deal(cards: usize);
        pub fn flip(card: usize, second: bool, mine: bool);
        #[wasm_bindgen(js_name = "match")]
        pub fn found(a: usize, b: usize, streak: u32, left: usize, mine: bool, word: &str);
        pub fn miss(a: usize, b: usize, mine: bool);
        pub fn turn(soon: bool);
        pub fn peek();
        pub fn hide();
        pub fn countdown(left: u32);
        pub fn outcome(name: &str);
        pub fn forget();
        #[wasm_bindgen(js_name = soundOn)]
        pub fn sound_on() -> bool;
        #[wasm_bindgen(js_name = setSound)]
        pub fn set_sound(on: bool);
    }
}

pub use js::{set_sound, sound_on};

/// What everyone sees of a board.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Snapshot {
    /// Changes when the cards are dealt.
    pub deal: u32,
    /// Face up, found ones included.
    pub up: Vec<bool>,
    pub found: Vec<bool>,
    /// `None` while there is nobody to announce.
    pub turn: Option<usize>,
    /// The next move is made on this device.
    pub mine: bool,
}

impl Snapshot {
    /// `None` without a board: outside a match, or watching a race.
    pub fn online(view: &View, you: &str) -> Option<Self> {
        if view.phase == Phase::Lobby || view.cards.is_empty() {
            return None;
        }
        let turn = view.turn.as_ref();
        Some(Self {
            deal: 0, // a rematch hides the found cards, which tells it is new
            up: view.cards.iter().map(Option::is_some).collect(),
            found: view.found.clone(),
            turn: turn.and_then(|id| view.people.iter().position(|person| person.id == *id)),
            // In a race the board is this player's own.
            mine: turn.is_none_or(|id| {
                let person = view.people.iter().find(|person| person.id == *id);
                person.is_some_and(|person| person.device() == you)
            }),
        })
    }

    fn left(&self) -> usize {
        self.found.iter().filter(|found| !**found).count() / 2
    }

    /// Face up and not found.
    fn guess(&self) -> Vec<usize> {
        (0..self.up.len())
            .filter(|i| self.up[*i] && !self.found[*i])
            .collect()
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Moment {
    Deal(usize),
    Flip {
        card: usize,
        second: bool,
        mine: bool,
    },
    Found {
        cards: (usize, usize),
        streak: u32,
        left: usize,
        mine: bool,
    },
    Miss {
        cards: (usize, usize),
        mine: bool,
    },
    Turn {
        soon: bool,
    },
    Peek,
    Hide,
}

/// The last board seen, and the matches in a row on it.
#[derive(Default)]
struct Watcher {
    last: Option<Snapshot>,
    turn: Option<usize>,
    streak: u32,
}

impl Watcher {
    fn see(&mut self, now: &Snapshot) -> Vec<Moment> {
        let last_turn = self.turn;
        self.turn = now.turn.or(self.turn);

        let last = self.last.replace(now.clone());
        let Some(last) = last.filter(|last| {
            // Found cards never turn back, so then it is another board.
            last.deal == now.deal
                && last.up.len() == now.up.len()
                && !(0..now.found.len()).any(|i| last.found[i] && !now.found[i])
        }) else {
            self.streak = 0;
            // Coming back to a match in progress is not a deal.
            let untouched = !now.up.contains(&true);
            return Vec::from_iter(untouched.then_some(Moment::Deal(now.up.len())));
        };

        let new = |before: &[bool], after: &[bool]| -> Vec<usize> {
            (0..after.len())
                .filter(|i| after[*i] && !before[*i])
                .collect()
        };
        let turned = new(&last.up, &now.up);
        let hidden = new(&now.up, &last.up);
        let found = new(&last.found, &now.found);
        let guess = now.guess();
        let mine = last.mine;

        if turned.len() > 2 || hidden.len() > 2 || found.len() > 2 {
            // More than one move at once: only everything turning is a moment. The rest was
            // missed without signal, and would all sound together.
            self.streak = 0;
            return if !now.up.contains(&false) && found.is_empty() {
                vec![Moment::Peek]
            } else if !last.up.contains(&false) {
                vec![Moment::Hide]
            } else {
                vec![]
            };
        }

        let mut moments: Vec<_> = turned
            .iter()
            .map(|card| Moment::Flip {
                card: *card,
                second: guess.len() == 2 || !found.is_empty(),
                mine,
            })
            .collect();
        if let [a, b] = found[..] {
            self.streak += 1;
            moments.push(Moment::Found {
                cards: (a, b),
                streak: self.streak,
                left: now.left(),
                mine,
            });
        }
        let mut missed = false;
        if let ([a, b], false) = (&guess[..], turned.is_empty()) {
            self.streak = 0;
            missed = true;
            moments.push(Moment::Miss {
                cards: (*a, *b),
                mine,
            });
        }
        if last_turn.is_some() && self.turn != last_turn {
            self.streak = 0;
            moments.push(Moment::Turn { soon: missed });
        }
        moments
    }
}

fn play(moment: Moment, t: &Text) {
    match moment {
        Moment::Deal(cards) => js::deal(cards),
        Moment::Flip { card, second, mine } => js::flip(card, second, mine),
        Moment::Found {
            cards: (a, b),
            streak,
            left,
            mine,
        } => {
            let word = if streak > 1 {
                (t.streak)(streak)
            } else {
                String::new()
            };
            js::found(a, b, streak, left, mine, &word)
        }
        Moment::Miss {
            cards: (a, b),
            mine,
        } => js::miss(a, b, mine),
        Moment::Turn { soon } => js::turn(soon),
        Moment::Peek => js::peek(),
        Moment::Hide => js::hide(),
    }
}

/// Call it with every new state of the board. `None`: no board on the screen.
#[hook]
pub fn use_effects(snapshot: Option<Snapshot>) {
    let t = use_text();
    let watcher = use_mut_ref(Watcher::default);

    use_effect_with_deps(
        move |snapshot: &Option<Snapshot>| {
            let mut watcher = watcher.borrow_mut();
            match snapshot {
                Some(snapshot) => watcher
                    .see(snapshot)
                    .into_iter()
                    .for_each(|moment| play(moment, t)),
                None => *watcher = Watcher::default(),
            }
        },
        snapshot,
    );
    use_effect_with_deps(|_| js::forget, ());
}

/// For the seconds before a race. The last call, with 0, starts it.
#[hook]
pub fn use_countdown(left: u32) {
    let last = use_mut_ref(|| 0);
    use_effect_with_deps(
        move |left| {
            // A race that was already going when the page opened is not announced.
            if last.replace(*left) > 0 || *left > 0 {
                js::countdown(*left);
            }
        },
        left,
    );
}

/// How a game ended, for whoever is on this device.
#[derive(Clone, Copy, PartialEq)]
pub enum Outcome {
    Win,
    Record,
    Draw,
    Loss,
}

/// For the results screen: plays once, when it opens.
#[hook]
pub fn use_outcome(outcome: Outcome) {
    use_effect_with_deps(
        move |_| {
            js::outcome(match outcome {
                Outcome::Win => "win",
                Outcome::Record => "record",
                Outcome::Draw => "draw",
                Outcome::Loss => "loss",
            });
            js::forget
        },
        (),
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use rules::{
        online::{Action, Outcome, Seat, SeatEvent, Setup, State},
        Mode,
    };

    fn board(up: &[usize], found: &[usize], turn: usize) -> Snapshot {
        Snapshot {
            deal: 0,
            up: (0..8)
                .map(|i| up.contains(&i) || found.contains(&i))
                .collect(),
            found: (0..8).map(|i| found.contains(&i)).collect(),
            turn: Some(turn),
            mine: true,
        }
    }
    fn flip(card: usize, second: bool) -> Moment {
        Moment::Flip {
            card,
            second,
            mine: true,
        }
    }
    fn found(cards: (usize, usize), streak: u32, left: usize) -> Moment {
        Moment::Found {
            cards,
            streak,
            left,
            mine: true,
        }
    }

    #[test]
    fn a_game() {
        let mut watcher = Watcher::default();
        let mut see = |up: &[usize], found: &[usize], turn| watcher.see(&board(up, found, turn));

        assert_eq!(see(&[], &[], 0), [Moment::Deal(8)]);
        assert_eq!(see(&[0, 1, 2, 3, 4, 5, 6, 7], &[], 0), [Moment::Peek]);
        assert_eq!(see(&[], &[], 0), [Moment::Hide]);

        assert_eq!(see(&[0], &[], 0), [flip(0, false)]);
        assert_eq!(see(&[], &[0, 1], 0), [flip(1, true), found((0, 1), 1, 3)]);
        assert_eq!(see(&[2], &[0, 1], 0), [flip(2, false)]);
        let second = see(&[], &[0, 1, 2, 3], 0);
        assert_eq!(second, [flip(3, true), found((2, 3), 2, 2)]);

        see(&[4], &[0, 1, 2, 3], 0);
        let miss = Moment::Miss {
            cards: (4, 6),
            mine: true,
        };
        let missed = see(&[4, 6], &[0, 1, 2, 3], 1);
        assert_eq!(missed, [flip(6, true), miss, Moment::Turn { soon: true }]);
        // The next player doesn't wait for the wrong pair to turn back.
        assert_eq!(see(&[5], &[0, 1, 2, 3], 1), [flip(5, false)]);
        let third = see(&[], &[0, 1, 2, 3, 4, 5], 1);
        assert_eq!(third, [flip(4, true), found((4, 5), 1, 1)]);

        assert_eq!(see(&[], &[], 0), [Moment::Deal(8)]);
    }

    #[test]
    fn a_wrong_pair_turning_back_is_silent() {
        let mut watcher = Watcher::default();
        watcher.see(&board(&[0, 2], &[], 0));
        assert_eq!(watcher.see(&board(&[], &[], 0)), []);
    }

    #[test]
    fn moves_missed_without_signal_are_silent() {
        let mut watcher = Watcher::default();
        watcher.see(&board(&[], &[], 0));
        assert_eq!(watcher.see(&board(&[6], &[0, 1, 2, 3], 1)), []);
    }

    #[test]
    fn moves_from_the_server() {
        let seat = |id: &str| Seat {
            id: id.to_string(),
            is_creator: id == "a",
        };
        let next = |outcome| match outcome {
            Outcome::Next(state) => state,
            other => panic!("{other:?}"),
        };
        let act = |state: &State, id, action| next(state.act(action, &seat(id), 0, [7; 32]));

        let mut state = State::new();
        for id in ["a", "b"] {
            state = next(state.seat(SeatEvent::Joined {
                id: id.to_string(),
                name: id.to_string(),
            }));
        }
        let setup = Setup {
            mode: Mode::Points,
            theme: "animals".to_string(),
            pairs: 4,
        };
        state = act(&state, "a", Action::Setup(setup));
        assert_eq!(Snapshot::online(&state.view(&seat("b")), "b"), None);
        state = act(&state, "a", Action::Start);

        // "b" watches "a" turn two cards.
        let mut watcher = Watcher::default();
        let mut see = |state: &State| {
            let view = state.view(&seat("b"));
            let turn = view.turn.clone();
            (
                watcher.see(&Snapshot::online(&view, "b").unwrap()),
                turn.unwrap(),
            )
        };
        let (moments, first) = see(&state);
        assert_eq!(moments, [Moment::Deal(8)]);
        let mine = first == "b";
        for card in [0, 1] {
            state = act(&state, &first, Action::Flip { card });
            let (moments, _) = see(&state);
            assert_eq!(
                moments[0],
                Moment::Flip {
                    card,
                    second: card == 1,
                    mine
                }
            );
        }
    }
}
