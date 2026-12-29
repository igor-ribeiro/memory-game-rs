use rules::{
    local::{Action, Player},
    Mode,
};
use web_sys::HtmlElement;
use yew::prelude::*;

use crate::{
    components::{
        game_provider::GameContext,
        theme_picker::ThemePicker,
        ui::{avatar, clock, faces, icon, Icon, ThemeButton},
    },
    effects::{use_outcome, Outcome},
    game::Game,
    storage::{load_record, save_record},
    text::{use_text, Lang, Text},
    theme::{themes, Theme},
};

const CONFETTI: usize = 28;

#[derive(Properties, PartialEq)]
pub struct Props {
    pub on_leave: Callback<()>,
    pub on_play_theme: Callback<&'static Theme>,
}

/// For a decided game: `winners()` is not empty.
#[function_component(Results)]
pub fn results(props: &Props) -> Html {
    let t = use_text();
    let game = use_context::<GameContext>().unwrap();
    let alone = game.players.len() == 1;

    // Not against `old_record`: opened again, this game's own is already saved.
    use_effect_with_deps(
        {
            let game = game.clone();
            move |_| {
                let score = solo_score(&game);
                let record = load_record(game.theme, game.mode);
                if alone && record.is_none_or(|record| score < record) {
                    save_record(game.theme, game.mode, score);
                }
            }
        },
        (),
    );

    let theme = game.theme;
    let winners = game.winners();
    let draw = winners.len() > 1;

    use_outcome(if draw {
        Outcome::Draw
    } else if alone && game.old_record.is_some_and(|old| solo_score(&game) < old) {
        Outcome::Record
    } else {
        Outcome::Win
    });

    let (heading, subtitle, scores) = if alone {
        solo(t, &game)
    } else {
        let mode = if game.mode == Mode::Time {
            t.time_mode
        } else {
            t.points_mode
        };
        let (heading, subtitle) = if draw {
            let names: Vec<_> = winners.iter().map(|i| shown_name(t, &game, *i)).collect();
            let names: Vec<_> = names.iter().map(String::as_str).collect();
            (t.draw.to_string(), (t.tied)(&t.names(&names)))
        } else {
            let name = shown_name(t, &game, winners[0]);
            ((t.won)(&name), format!("{}, {mode}", theme.name(t.lang)))
        };
        let scores = if game.players.len() == 2 {
            duel(t, &game)
        } else {
            ranking(t, &game)
        };
        (heading, subtitle, scores)
    };

    let again = if alone {
        t.play_again
    } else if draw {
        t.break_tie
    } else {
        t.rematch
    };
    let on_again = {
        let game = game.clone();
        move |_| game.dispatch(Action::RestartGame)
    };

    let next = theme_after(theme, t.lang);

    html! {
        <ResultsPage
            {heading}
            {subtitle}
            confetti={!draw}
            {theme}
            {next}
            next_label={t.up_next}
            next_action={Some((t.play, next.name(t.lang).to_string()))}
            on_theme={Some(props.on_play_theme.clone())}
        >
            {scores}
            <div class="choices">
                <button type="button" class="btn btn-main" onclick={on_again}>
                    {icon(Icon::Redo)}{again}
                </button>
                <button type="button" class="btn" onclick={props.on_leave.reform(|_| ())}>
                    {icon(Icon::Home)}{t.home}
                </button>
            </div>
        </ResultsPage>
    }
}

fn shown_name(t: &Text, game: &Game, player: usize) -> String {
    t.name_or_player(&game.players[player].name, player)
}

/// The one to suggest next.
pub fn theme_after(theme: &'static Theme, lang: Lang) -> &'static Theme {
    let themes = themes(lang);
    let position = themes.iter().position(|item| *item == theme).unwrap_or(0);
    themes[(position + 1) % themes.len()]
}

#[derive(Properties, PartialEq)]
pub struct PageProps {
    pub heading: String,
    pub subtitle: String,
    pub confetti: bool,
    pub theme: &'static Theme,
    pub next: &'static Theme,
    pub next_label: &'static str,
    /// The button for `next`, and what a wide screen adds to it.
    #[prop_or_default]
    pub next_action: Option<(&'static str, String)>,
    /// `None`: this person does not choose.
    #[prop_or_default]
    pub on_theme: Option<Callback<&'static Theme>>,
    pub children: Children,
}

/// What every end of game looks like, here and online.
#[function_component(ResultsPage)]
pub fn results_page(props: &PageProps) -> Html {
    let t = use_text();
    let picking = use_state(|| false);
    let title = use_node_ref();

    // The board is gone: tell a screen reader what came instead.
    use_effect_with_deps(
        |title| {
            if let Some(title) = title.cast::<HtmlElement>() {
                let _ = title.focus();
            }
        },
        title.clone(),
    );

    let (theme, next) = (props.theme, props.next);
    let themes = themes(t.lang);
    let position = themes.iter().position(|item| *item == theme).unwrap_or(0);
    let others = (1..themes.len())
        .map(|i| themes[(position + i) % themes.len()])
        .filter(|item| *item != next)
        .take(4);
    let open_picker = |open: bool| {
        let picking = picking.clone();
        Callback::from(move |_: ()| picking.set(open))
    };

    html! {
        <main class="results">
            if props.confetti {
                <div class="confetti" aria-hidden="true">
                    {for (0..CONFETTI).map(|i| html! {
                        <i style={format!(
                            "left: {}%; top: {}%; rotate: {}deg",
                            i * 37 % 100, i * 53 % 88, i * 47 % 90,
                        )}></i>
                    })}
                </div>
            }

            <section class="results-panel">
                <div>
                    <h1 class="title" ref={title} tabindex="-1">{&props.heading}</h1>
                    <p>{&props.subtitle}</p>
                </div>
                {for props.children.iter()}
            </section>

            <section class="results-themes">
                <div class="next-theme">
                    <span class="hand" aria-hidden="true">{faces(next, 3)}</span>
                    <div>
                        <span>{props.next_label}</span>
                        <h2>{next.name(t.lang)}</h2>
                        <span>{(t.pairs)(next.pairs as i64)}</span>
                    </div>
                    if let (Some((action, more)), Some(on_theme)) = (&props.next_action, &props.on_theme) {
                        <button type="button" class="btn" onclick={on_theme.reform(move |_| next)}>
                            {*action}<span class="only-wide">{more}</span>{icon(Icon::Next)}
                        </button>
                    }
                </div>
                if let Some(on_theme) = &props.on_theme {
                    <div class="other-themes">
                        <span class="only-wide">{t.other_theme}</span>
                        <button type="button" class="btn" onclick={open_picker(true).reform(|_| ())}>
                            {icon(Icon::Search)}{t.all_themes}
                        </button>
                        <div class="theme-row only-wide">
                            {for others.map(|theme| html! {
                                <ThemeButton key={theme.id} {theme} on_pick={on_theme.clone()} />
                            })}
                        </div>
                    </div>
                }
            </section>

            if let (true, Some(on_theme)) = (*picking, &props.on_theme) {
                <ThemePicker
                    selected={theme}
                    on_pick={
                        let (picking, on_theme) = (picking.clone(), on_theme.clone());
                        Callback::from(move |theme| {
                            picking.set(false);
                            on_theme.emit(theme);
                        })
                    }
                    on_close={open_picker(false)}
                />
            }
        </main>
    }
}

/// What a record is made of. Lower is better.
fn solo_score(game: &Game) -> i64 {
    match game.mode {
        Mode::Points => game.players[0].attempts as i64,
        Mode::Time => game.players[0].time.unwrap_or(0),
    }
}

fn solo(t: &Text, game: &Game) -> (String, String, Html) {
    let timed = game.mode == Mode::Time;
    let score = solo_score(game);
    let beaten_by = game.old_record.map(|old| old - score).filter(|by| *by > 0);
    let show = |score| {
        if timed {
            clock(score)
        } else {
            format!("{score}")
        }
    };
    let pairs = game.theme.pairs;

    let (heading, subtitle) = match beaten_by {
        Some(by) if timed => (t.new_record, (t.found_all_faster)(pairs, by)),
        Some(by) => (t.new_record, (t.found_all_fewer)(pairs, by)),
        None => (t.well_done, (t.found_all)(pairs)),
    };

    let box_ = |label: &str, value: String, best: bool| {
        html! {
            <li class="info result-box" data-active={best.to_string()}>
                <span class="result-value">{value}</span>
                <span>{label}</span>
            </li>
        }
    };

    let scores = html! {
        <>
            <ul class="result-boxes">
                {box_(if timed { t.time } else { t.moves_label }, show(score), beaten_by.is_some())}
                if let Some(old) = game.old_record {
                    {box_(if beaten_by.is_some() { t.old_record } else { t.record }, show(old), false)}
                }
                if timed {
                    {box_(t.moves_label, game.players[0].attempts.to_string(), false)}
                }
            </ul>
            <span class="hand" aria-hidden="true">{faces(game.theme, 3)}</span>
        </>
    };

    (heading.to_string(), subtitle, scores)
}

fn score(t: &Text, game: &Game, player: &Player) -> (String, &'static str) {
    match game.mode {
        Mode::Points => (
            player.points.to_string(),
            (t.pair_unit)(player.points as usize),
        ),
        Mode::Time => (clock(player.time.unwrap_or(0)), t.minutes),
    }
}

fn duel(t: &Text, game: &Game) -> Html {
    let winners = game.winners();
    let won = |i| winners == [i];

    html! {
        <ul class="result-boxes">
            {for game.players.iter().enumerate().map(|(i, player)| {
                let (value, unit) = score(t, game, player);
                let name = shown_name(t, game, i);
                html! {
                    <li class="info result-box" data-active={won(i).to_string()}>
                        <span class="result-player">
                            if won(i) {
                                <span class="crown">{icon(Icon::Crown)}</span>
                            }
                            {avatar(&name, i)}
                        </span>
                        <span class="result-name">{name}</span>
                        <span class="result-value">{value}</span>
                        <span>{unit}</span>
                    </li>
                }
            })}
        </ul>
    }
}

fn ranking(t: &Text, game: &Game) -> Html {
    // Lower is better, in both modes.
    let rank = |player: &Player| match game.mode {
        Mode::Points => -(player.points as i64),
        Mode::Time => player.time.unwrap_or(i64::MAX),
    };
    let mut players: Vec<_> = game.players.iter().enumerate().collect();
    players.sort_by_key(|(_, player)| rank(player));
    let best = rank(players[0].1);

    html! {
        <ol class="ranking">
            {for players.iter().map(|(i, player)| {
                let place = 1 + players.iter().filter(|(_, other)| rank(other) < rank(player)).count();
                let (value, unit) = score(t, game, player);
                let detail = match game.mode {
                    Mode::Points => (t.moves)(player.attempts as usize),
                    Mode::Time if place == 1 => t.fastest.to_string(),
                    Mode::Time => (t.seconds_behind)(rank(player) - best),
                };
                let name = shown_name(t, game, *i);
                html! {
                    <li class="info ranking-row" data-active={(place == 1).to_string()}>
                        <span class="ranking-place">{(t.place)(place)}</span>
                        {avatar(&name, *i)}
                        <span class="player-name">{name}</span>
                        <span class="player-state">{detail}</span>
                        <span class="player-value">{value}</span>
                        <span class="ranking-unit">{unit}</span>
                    </li>
                }
            })}
        </ol>
    }
}
