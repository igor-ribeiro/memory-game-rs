//! Up to four players on one device.

use crate::{
    board::{deck, Board, Flip},
    Mode, Seed,
};
use serde::{Deserialize, Serialize};

pub const MAX_PLAYERS: usize = 4;
/// Goes up when a saved `Game` means something else than before.
pub const VERSION: u32 = 1;
/// How long all cards are shown before a game.
const FLASH_MS: i64 = 3000;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Player {
    pub name: String,
    pub points: usize,
    /// Seconds for the whole board. `None`: no run yet in this round.
    pub time: Option<i64>,
    /// Times two cards were turned, right or wrong. In time mode: in the last run.
    pub attempts: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Card {
    pub value: usize,
    pub flipped: bool,
    pub found: bool,
    /// A position in `players`.
    pub found_by: Option<usize>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Game {
    pub mode: Mode,
    pub players: Vec<Player>,
    /// Whose turn it is, as a position in `players`.
    pub turn: usize,
    /// Goes up when the cards are shuffled.
    pub shuffles: u32,
    pub started: bool,
    /// Every pair is found. In time mode others may still have to run: see `winners`.
    pub board_done: bool,
    /// Whether the last flip made a pair. `None`: it was the first of two.
    pub last_guess: Option<bool>,
    /// Time mode: when the current run's first card was turned.
    pub run_started_at: Option<i64>,
    deck: Vec<usize>,
    board: Board,
    found_by: Vec<Option<usize>>,
    flash_until: Option<i64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    FlipCard(usize),
    /// Shows every card for a moment. Only before the first flip.
    FlashCards,
    /// What `time_up_at` was for.
    TimeUp,
    /// New cards, same turn. In points mode everyone is back to 0.
    RestartTurn,
    /// New cards, from the first player, without points or times.
    RestartGame,
}

impl Game {
    /// Panics unless there are 1 to `MAX_PLAYERS` names.
    pub fn new(names: Vec<String>, mode: Mode, pairs: usize, seed: Seed) -> Self {
        assert!(
            (1..=MAX_PLAYERS).contains(&names.len()),
            "a local game is for 1 to {MAX_PLAYERS} players"
        );
        let player = |name| Player {
            name,
            points: 0,
            time: None,
            attempts: 0,
        };
        Self {
            mode,
            players: names.into_iter().map(player).collect(),
            turn: 0,
            shuffles: 0,
            started: false,
            board_done: false,
            last_guess: None,
            run_started_at: None,
            deck: deck(pairs, seed),
            board: Board::new(pairs * 2),
            found_by: vec![None; pairs * 2],
            flash_until: None,
        }
    }

    /// Goes on with a saved game. `None`: it is not one for that many pairs.
    ///
    /// The run's clock went on meanwhile. Cards up only for a moment are turned back, so that
    /// opening the game again is not another look at them.
    pub fn resume(mut self, pairs: usize, now: i64) -> Option<Self> {
        let mut values = self.deck.clone();
        values.sort_unstable();
        let fits = values
            .iter()
            .copied()
            .eq((0..pairs).flat_map(|value| [value, value]))
            && self.board.fits(values.len())
            && self.board_done == self.board.is_done()
            && (1..=MAX_PLAYERS).contains(&self.players.len())
            && self.turn < self.players.len()
            && self.found_by.len() == values.len()
            && self.cards().all(|card| match card.found_by {
                Some(player) => card.found && player < self.players.len(),
                None => !card.found,
            });
        if !fits {
            return None;
        }
        if self.time_up_at().is_some() {
            self.board.hide();
            self.flash_until = None;
        }
        // The device's clock may have been set back
        self.run_started_at = self.run_started_at.map(|started_at| started_at.min(now));
        Some(self)
    }

    /// `None`: nothing happened. `seed` is only used by the restarts.
    pub fn act(&self, action: Action, now: i64, seed: Seed) -> Option<Self> {
        let mut next = self.clone();
        match action {
            Action::FlipCard(card) => {
                if self.flash_until.is_some() {
                    return None;
                }
                let flip = next.board.flip(&self.deck, card, now)?;
                next.flipped(flip, now);
            }
            Action::FlashCards => {
                if self.started {
                    return None;
                }
                next.started = true;
                next.flash_until = Some(now + FLASH_MS);
            }
            Action::TimeUp => {
                self.time_up_at()?;
                next.board.hide();
                next.flash_until = None;
            }
            Action::RestartTurn => {
                if self.mode == Mode::Points {
                    next.clear_scores();
                }
                next.shuffle(seed);
            }
            Action::RestartGame => {
                next.clear_scores();
                next.turn = 0;
                next.shuffle(seed);
            }
        }
        Some(next)
    }

    /// When to send `TimeUp`: a wrong pair, or all cards, turn back.
    pub fn time_up_at(&self) -> Option<i64> {
        self.board.hide_at.or(self.flash_until)
    }

    pub fn cards(&self) -> impl Iterator<Item = Card> + '_ {
        self.deck.iter().enumerate().map(|(i, value)| Card {
            value: *value,
            flipped: self.flash_until.is_some() || self.board.is_up(i),
            found: self.board.found[i],
            found_by: self.found_by[i],
        })
    }

    /// Positions in `players`. Empty until it is decided, and more than one is a draw.
    /// Points: when the board is done. Time: when everyone has a time.
    pub fn winners(&self) -> Vec<usize> {
        let best = match self.mode {
            Mode::Points if !self.board_done => return vec![],
            Mode::Points => self.players.iter().map(|player| player.points).max(),
            Mode::Time if !self.everyone_has_a_time() => return vec![],
            Mode::Time => {
                let best = self.players.iter().filter_map(|player| player.time).min();
                return self.players_with(|player| player.time == best);
            }
        };
        self.players_with(|player| Some(player.points) == best)
    }

    fn players_with(&self, check: impl Fn(&Player) -> bool) -> Vec<usize> {
        (0..self.players.len())
            .filter(|i| check(&self.players[*i]))
            .collect()
    }

    fn flipped(&mut self, flip: Flip, now: i64) {
        self.started = true;
        self.last_guess = match flip {
            Flip::First => None,
            Flip::Hit(pair) => {
                for card in pair {
                    self.found_by[card] = Some(self.turn);
                }
                Some(true)
            }
            Flip::Miss => Some(false),
        };
        self.board_done = self.board.is_done();

        // The last round's times stay up until the next one begins
        if self.mode == Mode::Time && self.run_started_at.is_none() {
            if self.everyone_has_a_time() {
                self.clear_scores();
            }
            self.players[self.turn].attempts = 0;
        }
        if self.last_guess.is_some() {
            self.players[self.turn].attempts += 1;
        }

        match self.mode {
            Mode::Points => match flip {
                Flip::First => {}
                Flip::Hit(_) => self.players[self.turn].points += 1,
                Flip::Miss => self.pass_turn(),
            },
            Mode::Time => {
                let started_at = *self.run_started_at.get_or_insert(now);
                if self.board_done {
                    self.players[self.turn].time = Some((now - started_at) / 1000);
                    self.run_started_at = None;
                    self.pass_turn();
                }
            }
        }
    }

    fn pass_turn(&mut self) {
        self.turn = (self.turn + 1) % self.players.len();
    }

    fn everyone_has_a_time(&self) -> bool {
        self.players.iter().all(|player| player.time.is_some())
    }

    fn clear_scores(&mut self) {
        for player in &mut self.players {
            player.points = 0;
            player.time = None;
            player.attempts = 0;
        }
    }

    fn shuffle(&mut self, seed: Seed) {
        let cards = self.deck.len();
        self.deck = deck(cards / 2, seed);
        self.board = Board::new(cards);
        self.found_by = vec![None; cards];
        self.shuffles += 1;
        self.started = false;
        self.board_done = false;
        self.last_guess = None;
        self.run_started_at = None;
        self.flash_until = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::MISS_MS;

    const PAIRS: usize = 12;
    const SEED: Seed = [7; 32];

    fn game(players: usize, mode: Mode) -> Game {
        let names = (1..=players).map(|n| format!("P{n}")).collect();
        Game::new(names, mode, PAIRS, SEED)
    }
    fn act(game: &Game, action: Action, now: i64) -> Game {
        game.act(action, now, [now as u8; 32])
            .expect("something happens")
    }
    fn flip(game: &Game, card: usize, now: i64) -> Game {
        act(game, Action::FlipCard(card), now)
    }
    /// Two cards of the same value, not found yet.
    fn a_pair(game: &Game) -> (usize, usize) {
        let first = game.cards().position(|card| !card.found).unwrap();
        let second = game
            .deck
            .iter()
            .rposition(|value| *value == game.deck[first]);
        (first, second.unwrap())
    }
    /// The last wrong pair turned back.
    fn hidden(game: &Game) -> Game {
        game.act(Action::TimeUp, 0, SEED).unwrap_or(game.clone())
    }
    fn hit(game: &Game, now: i64) -> Game {
        let (first, second) = a_pair(game);
        flip(&flip(&hidden(game), first, now), second, now)
    }
    fn miss(game: &Game, now: i64) -> Game {
        let (first, twin) = a_pair(game);
        let other = game
            .cards()
            .enumerate()
            .position(|(i, card)| !card.found && i != first && i != twin);
        flip(&flip(&hidden(game), first, now), other.unwrap(), now)
    }
    /// A whole board in `seconds`, from the first flip to the last.
    fn run(game: &Game, seconds: i64) -> Game {
        let mut game = hit(game, 0);
        while !game.board_done {
            game = hit(&game, seconds * 1000);
        }
        game
    }
    fn points(game: &Game) -> Vec<usize> {
        game.players.iter().map(|player| player.points).collect()
    }
    fn times(game: &Game) -> Vec<Option<i64>> {
        game.players.iter().map(|player| player.time).collect()
    }
    /// Each player in turn finds that many pairs, then misses. The last one ends the board.
    fn play_points(scores: &[usize]) -> Game {
        assert_eq!(scores.iter().sum::<usize>(), PAIRS);
        let mut game = game(scores.len(), Mode::Points);
        for (player, score) in scores.iter().enumerate() {
            assert_eq!(game.turn, player);
            for _ in 0..*score {
                game = hit(&game, 0);
            }
            if player + 1 < scores.len() {
                game = miss(&game, 0);
            }
        }
        game
    }

    #[test]
    fn points_the_turn_goes_around_with_any_number_of_players() {
        for players in 1..=MAX_PLAYERS {
            let mut game = game(players, Mode::Points);
            for turn in 0..players * 2 {
                assert_eq!(game.turn, turn % players);
                game = hit(&game, 0);
                assert_eq!(game.turn, turn % players, "a pair is another go");
                assert_eq!(game.last_guess, Some(true));
                if !game.board_done && turn + 1 < players * 2 {
                    game = miss(&game, 0);
                    assert_eq!(game.last_guess, Some(false));
                }
            }
            assert_eq!(points(&game), vec![2; players]);
            assert!(game.winners().is_empty(), "not decided yet");
        }
    }

    #[test]
    fn points_the_most_pairs_win_and_equals_draw() {
        for (scores, winners) in [
            (&[12][..], vec![0]),
            (&[5, 7], vec![1]),
            (&[6, 6], vec![0, 1]),
            (&[6, 2, 4], vec![0]),
            (&[5, 2, 5], vec![0, 2]),
            (&[4, 4, 4], vec![0, 1, 2]),
            (&[1, 2, 3, 6], vec![3]),
            (&[5, 0, 5, 2], vec![0, 2]),
            (&[3, 3, 3, 3], vec![0, 1, 2, 3]),
        ] {
            let game = play_points(scores);
            assert!(game.board_done);
            assert_eq!(points(&game), scores);
            assert_eq!(game.winners(), winners, "{scores:?}");
        }
    }

    #[test]
    fn time_each_player_runs_the_whole_board_and_the_fastest_wins() {
        for (seconds, winners) in [
            (&[30][..], vec![0]),
            (&[30, 20], vec![1]),
            (&[30, 30], vec![0, 1]),
            (&[30, 40, 25], vec![2]),
            (&[25, 40, 25], vec![0, 2]),
            (&[9, 40, 25, 10], vec![0]),
            (&[50, 9, 9, 9], vec![1, 2, 3]),
            (&[9, 0, 8, 7], vec![1]), // under a second is still a time
        ] {
            let mut game = game(seconds.len(), Mode::Time);
            for (player, time) in seconds.iter().enumerate() {
                assert_eq!(game.turn, player);
                assert!(game.winners().is_empty(), "someone has no time yet");
                game = run(&game, *time);
                assert_eq!(game.players[player].time, Some(*time));
                if player + 1 < seconds.len() {
                    game = act(&game, Action::RestartTurn, 1);
                }
            }
            assert_eq!(game.turn, 0);
            assert_eq!(game.winners(), winners, "{seconds:?}");
        }
    }

    #[test]
    fn a_found_card_remembers_who_found_it() {
        let by = |game: &Game, player| {
            game.cards()
                .filter(|card| card.found_by == player && card.found == player.is_some())
                .count()
        };
        // The last pair too, when the turn has already passed
        let points = play_points(&[5, 1, 6]);
        assert_eq!([0, 1, 2].map(|i| by(&points, Some(i))), [10, 2, 12]);
        assert_eq!(by(&act(&points, Action::RestartGame, 1), None), PAIRS * 2);

        let race = run(&game(2, Mode::Time), 5);
        assert_eq!((race.turn, by(&race, Some(0))), (1, PAIRS * 2));
        let race = act(&race, Action::RestartTurn, 1);
        assert_eq!(by(&race, None), PAIRS * 2);
        assert_eq!(by(&hit(&race, 0), Some(1)), 2);
    }

    #[test]
    fn an_attempt_is_two_cards_right_or_wrong() {
        let attempts =
            |game: &Game| -> Vec<usize> { game.players.iter().map(|p| p.attempts).collect() };

        let solo = game(1, Mode::Points);
        assert_eq!(attempts(&flip(&solo, 0, 0)), [0]);
        let solo = hit(&miss(&solo, 0), 0);
        assert_eq!((attempts(&solo), points(&solo)), (vec![2], vec![1]));
        assert_eq!(attempts(&act(&solo, Action::RestartTurn, 1)), [0]);

        let group = miss(&hit(&miss(&game(3, Mode::Points), 0), 0), 0);
        assert_eq!(attempts(&group), [1, 2, 0]);
        assert_eq!(attempts(&act(&group, Action::RestartGame, 1)), [0, 0, 0]);

        // Time: the finished run keeps its count, a restarted one starts over
        let race = run(&miss(&game(2, Mode::Time), 0), 5);
        let race = act(&race, Action::RestartTurn, 1);
        assert_eq!(attempts(&race), [PAIRS + 1, 0]);
        let race = act(&miss(&race, 0), Action::RestartTurn, 2);
        assert_eq!(attempts(&hit(&race, 0)), [PAIRS + 1, 1]);
    }

    #[test]
    fn time_a_miss_keeps_the_turn() {
        let game = miss(&game(3, Mode::Time), 0);
        assert_eq!((game.turn, game.run_started_at), (0, Some(0)));
    }

    #[test]
    fn time_the_last_rounds_times_stay_until_the_next_first_flip() {
        for players in 1..=MAX_PLAYERS {
            let mut game = game(players, Mode::Time);
            for _ in 0..players {
                game = act(&run(&game, 5), Action::RestartTurn, 1);
            }
            assert_eq!(times(&game), vec![Some(5); players]);
            assert_eq!(game.winners().len(), players);
            let game = flip(&game, 0, 0);
            assert_eq!(times(&game), vec![None; players]);
            assert!(game.winners().is_empty());
        }
    }

    #[test]
    fn restarting_a_turn_keeps_the_player_and_restarting_the_game_does_not() {
        for players in 2..=MAX_PLAYERS {
            let points_game = miss(&hit(&game(players, Mode::Points), 0), 0);
            let turn = act(&points_game, Action::RestartTurn, 1);
            assert_eq!((turn.turn, points(&turn)), (1, vec![0; players]));

            let time_game = act(&run(&game(players, Mode::Time), 5), Action::RestartTurn, 1);
            let half = flip(&time_game, 0, 0);
            let turn = act(&half, Action::RestartTurn, 2);
            assert_eq!((turn.turn, turn.players[0].time), (1, Some(5)));
            assert_eq!(turn.run_started_at, None);

            for before in [points_game, half] {
                let after = act(&before, Action::RestartGame, 3);
                assert_eq!(after.turn, 0);
                assert_eq!(points(&after), vec![0; players]);
                assert_eq!(times(&after), vec![None; players]);
                assert!(!after.started && after.cards().all(|card| !card.flipped));
                assert_eq!(after.shuffles, before.shuffles + 1);
                assert_ne!(after.deck, before.deck);
            }
        }
    }

    #[test]
    fn a_wrong_pair_turns_back_when_its_time_is_up_or_at_the_next_flip() {
        let missed = miss(&game(2, Mode::Points), 100);
        assert_eq!(missed.time_up_at(), Some(100 + MISS_MS));
        let up = |game: &Game| game.cards().filter(|card| card.flipped).count();
        assert_eq!(up(&missed), 2);

        let hidden = act(&missed, Action::TimeUp, 700);
        assert_eq!((up(&hidden), hidden.time_up_at()), (0, None));
        let card = missed.cards().position(|card| !card.flipped).unwrap();
        let next = flip(&missed, card, 200);
        assert_eq!((up(&next), next.time_up_at()), (1, None));
    }

    #[test]
    fn all_cards_show_for_a_moment_only_before_the_start() {
        let shown = act(&game(1, Mode::Time), Action::FlashCards, 0);
        assert!(shown.cards().all(|card| card.flipped && !card.found));
        assert_eq!(shown.act(Action::FlipCard(0), 1, SEED), None);
        assert_eq!(shown.time_up_at(), Some(FLASH_MS));

        let hidden = act(&shown, Action::TimeUp, FLASH_MS);
        assert!(hidden.cards().all(|card| !card.flipped));
        assert_eq!(hidden.run_started_at, None);
        assert_eq!(hidden.act(Action::FlashCards, 1, SEED), None);
    }

    /// Closed and opened again.
    fn reopened(game: &Game, now: i64) -> Game {
        let saved = serde_json::to_string(game).unwrap();
        let read: Game = serde_json::from_str(&saved).unwrap();
        read.resume(PAIRS, now).expect("the same game")
    }

    #[test]
    fn a_saved_game_goes_on_where_it_was() {
        for mode in [Mode::Points, Mode::Time] {
            for players in 1..=MAX_PLAYERS {
                let new = game(players, mode);
                let half = hidden(&miss(&hit(&new, 5), 5));
                let one_up = flip(&half, a_pair(&half).0, 6);
                let done = run(&new, 9);
                // Between two players, or the end
                let next = act(&done, Action::RestartTurn, 1);
                for game in [new, half, one_up, done, next] {
                    assert_eq!(reopened(&game, 1000), game);
                }
            }
        }
    }

    #[test]
    fn a_saved_run_keeps_its_clock_going() {
        let started = reopened(&hit(&game(1, Mode::Time), 0), 60_000);
        assert_eq!(run(&started, 90).players[0].time, Some(90));

        // Never below zero
        let ahead = reopened(&hit(&game(1, Mode::Time), 50_000), 10_000);
        assert_eq!(ahead.run_started_at, Some(10_000));
    }

    #[test]
    fn opening_a_saved_game_is_not_another_look() {
        let missed = miss(&game(2, Mode::Points), 100);
        assert_eq!(reopened(&missed, 101), hidden(&missed));

        let spying = act(&game(1, Mode::Time), Action::FlashCards, 0);
        let back = reopened(&spying, 1);
        assert_eq!(back, hidden(&spying));
        assert_eq!(back.act(Action::FlashCards, 2, SEED), None);
        assert!(back.act(Action::FlipCard(0), 2, SEED).is_some());
    }

    #[test]
    fn a_saved_game_that_makes_no_sense_is_dropped() {
        let game = flip(&hit(&game(2, Mode::Points), 0), 5, 0);
        assert_eq!(game.clone().resume(PAIRS + 1, 0), None, "the theme grew");

        let broken: [fn(&mut Game); 10] = [
            |game| game.turn = 2,
            |game| game.players.clear(),
            |game| game.players = vec![game.players[0].clone(); 5],
            |game| game.deck[0] = 99,
            |game| game.board = Board::new(4),
            |game| game.board_done = true,
            |game| game.board.found = vec![true; PAIRS * 2],
            |game| game.found_by.clear(),
            |game| game.found_by = vec![None; PAIRS * 2],
            |game| *game.found_by.iter_mut().flatten().next().unwrap() = 2,
        ];
        for (i, damage) in broken.iter().enumerate() {
            let mut game = game.clone();
            damage(&mut game);
            assert_eq!(game.resume(PAIRS, 0), None, "{i}");
        }
    }

    #[test]
    fn what_can_not_be_done_changes_nothing() {
        let game = flip(&game(1, Mode::Points), 0, 0);
        assert_eq!(game.act(Action::FlipCard(0), 0, SEED), None);
        assert_eq!(game.act(Action::FlipCard(999), 0, SEED), None);
        assert_eq!(game.act(Action::TimeUp, 0, SEED), None);
    }

    #[test]
    #[should_panic(expected = "1 to 4 players")]
    fn five_are_too_many() {
        game(5, Mode::Points);
    }
}
