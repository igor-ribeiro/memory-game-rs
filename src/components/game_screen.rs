use gloo_timers::callback::{Interval, Timeout};
use rules::{local::Action, Mode};
use yew::prelude::*;

use crate::{
    components::{
        board::{Board, CardFace, Finder},
        game_provider::GameContext,
        language_switch::LanguageSwitch,
        results::Results,
        sound_button::SoundButton,
        ui::{avatar, clock, icon, Dialog, Icon},
    },
    effects::{use_effects, Snapshot},
    game::now,
    storage::load_record,
    text::{use_text, Text},
    theme::Theme,
};

/// The last pair stays up this long before the results.
pub const BOARD_DONE_MS: u32 = 1200;

#[derive(Properties, PartialEq)]
pub struct Props {
    pub on_leave: Callback<()>,
    pub on_play_theme: Callback<&'static Theme>,
}

#[function_component(GameScreen)]
pub fn game_screen(props: &Props) -> Html {
    let t = use_text();
    let game = use_context::<GameContext>().unwrap();
    let menu_open = use_state(|| false);
    // A game opened again when done goes straight to what comes next.
    let board_left = use_state(|| game.board_done);

    use_effect_with_deps(
        {
            let board_left = board_left.clone();
            move |board_done: &bool| {
                if !*board_done {
                    board_left.set(false);
                }
                let timeout =
                    board_done.then(|| Timeout::new(BOARD_DONE_MS, move || board_left.set(true)));
                move || drop(timeout)
            }
        },
        game.board_done,
    );

    let board_left = game.board_done && *board_left;
    let decided = !game.winners().is_empty();

    use_effects(Some(Snapshot {
        deal: game.shuffles,
        up: game.cards().map(|card| card.flipped).collect(),
        found: game.cards().map(|card| card.found).collect(),
        // The rules pass the turn with the last pair: announced with the dialog.
        turn: (!game.board_done || (board_left && !decided)).then_some(game.turn),
        mine: true,
    }));

    if board_left && decided {
        return html! {
            <Results on_leave={props.on_leave.clone()} on_play_theme={props.on_play_theme.clone()} />
        };
    }

    let theme = game.theme;
    let alone = game.players.len() == 1;
    let timed = game.mode == Mode::Time;
    let player = &game.players[game.turn];
    let name = |i: usize| t.name_or_player(&game.players[i].name, i);
    let found = game.cards().filter(|card| card.found).count() / 2;
    let all = theme.pairs as usize;

    let send = |action: Action| {
        let game = game.clone();
        Callback::from(move |_: ()| game.dispatch(action))
    };
    let on_flip = {
        let game = game.clone();
        Callback::from(move |card| game.dispatch(Action::FlipCard(card)))
    };
    let restart = send(Action::RestartGame);
    let peek = send(Action::FlashCards);

    let (title, subtitle) = if alone {
        let mode = if timed { t.time_mode } else { t.points_mode };
        (
            t.alone.to_string(),
            format!("{}, {mode}", theme.name(t.lang)),
        )
    } else if timed && game.board_done {
        (t.next_player.to_string(), theme.name(t.lang).to_string())
    } else {
        ((t.turn_of)(&name(game.turn)), (t.pairs_of)(found, all))
    };

    let tiles: Html = if alone {
        let record = load_record(theme, game.mode).map(|record| {
            let record = if timed {
                clock(record)
            } else {
                record.to_string()
            };
            stat(Icon::Crown, t.record, html! { {record} }, "only-wide")
        });
        let first = if timed {
            let time = match (game.run_started_at, player.time) {
                (Some(started_at), _) => html! { <Clock {started_at} /> },
                (None, time) => html! { {clock(time.unwrap_or(0))} },
            };
            stat(Icon::Clock, t.time, time, "")
        } else {
            stat(Icon::Redo, t.moves_label, html! { {player.attempts} }, "")
        };

        html! { <>{first}{stat(Icon::Star, t.pairs_label, html! { <span data-score="">{(t.of)(found, all)}</span> }, "")}{for record}</> }
    } else {
        game.players
            .iter()
            .enumerate()
            .map(|(i, player)| {
                // The rules already moved on to the next player.
                let playing = i == game.turn && !(timed && game.board_done);
                let (state, value) = if timed {
                    match (game.run_started_at.filter(|_| playing), player.time) {
                        (Some(started_at), _) => (t.playing, html! { <Clock {started_at} /> }),
                        (None, Some(time)) => (t.finished, html! { {clock(time)} }),
                        (None, None) if playing => (t.playing, html! { {clock(0)} }),
                        (None, None) => (t.later, html! { {clock(0)} }),
                    }
                } else {
                    let state = if playing { t.playing } else { t.waiting };
                    (state, html! { {player.points} })
                };

                let name = name(i);
                html! {
                    <li class="info player" data-active={playing.to_string()}>
                        {avatar(&name, i)}
                        <span class="player-name">{name}</span>
                        <span class="player-state">{state}</span>
                        <span class="player-value" data-score={(playing && !timed).then_some("")}>{value}</span>
                    </li>
                }
            })
            .collect()
    };

    let leave = props.on_leave.reform(|_: MouseEvent| ());
    let set_menu = |open: bool| {
        let menu_open = menu_open.clone();
        Callback::from(move |_: ()| menu_open.set(open))
    };
    let menu_action = |action: &Callback<()>| {
        let menu_open = menu_open.clone();
        action.reform(move |_: MouseEvent| menu_open.set(false))
    };
    let peek_button = |label: &'static str, class: &'static str| {
        html! {
            <button
                type="button"
                class={classes!("btn", class, (!game.started).then_some("btn-yellow"))}
                disabled={game.started}
                onclick={peek.reform(|_| ())}
            >
                {icon(Icon::Eye)}{label}
            </button>
        }
    };

    html! {
        <main class="game">
            <div class="game-bar"></div>
            <div class="game-title">
                <h1>{title}</h1>
                <p>{subtitle}</p>
            </div>
            <ul class="game-tiles">{tiles}</ul>
            <Board
                {theme}
                cards={game.cards().map(|card| CardFace {
                    value: Some(card.value),
                    flipped: card.flipped,
                    found: card.found,
                }).collect::<Vec<_>>()}
                done={game.board_done}
                deal={game.shuffles}
                finders={if alone || timed {
                    vec![]
                } else {
                    game.cards().map(|card| card.found_by.map(|player| Finder {
                        name: name(player),
                        player,
                    })).collect::<Vec<_>>()
                }}
                player={(!alone && !timed).then_some(game.turn)}
                {on_flip}
            />
            <div class="game-actions">
                {peek_button(t.spy_cards, "only-wide")}
                <button type="button" class="btn only-wide" onclick={restart.reform(|_| ())}>
                    {icon(Icon::Redo)}{t.restart}
                </button>
                <SoundButton class="only-wide" />
                <LanguageSwitch class="only-wide" />
                if !game.started {
                    {peek_button(t.spy, "only-compact")}
                }
                <button
                    type="button"
                    class={classes!("btn", (!game.started).then_some("only-wide"))}
                    onclick={leave.clone()}
                >
                    {icon(Icon::Back)}{t.leave}
                </button>
                <button
                    type="button"
                    class="btn btn-icon only-compact"
                    aria-label={t.more_options}
                    onclick={set_menu(true).reform(|_| ())}
                >
                    {icon(Icon::Menu)}
                </button>
            </div>

            if *menu_open {
                <Dialog label={t.options} on_close={set_menu(false)}>
                    <div class="stack">
                        <div class="menu-title">
                            <h2 class="title">{t.options}</h2>
                            <button
                                type="button"
                                class="btn btn-icon"
                                aria-label={t.close}
                                onclick={set_menu(false).reform(|_| ())}
                            >
                                {icon(Icon::Close)}
                            </button>
                        </div>
                        <button
                            type="button"
                            class="btn menu-item"
                            disabled={game.started}
                            onclick={menu_action(&peek)}
                        >
                            {icon(Icon::Eye)}
                            <span>{t.spy_cards}<small>{t.spy_hint}</small></span>
                        </button>
                        <button type="button" class="btn menu-item" onclick={menu_action(&restart)}>
                            {icon(Icon::Redo)}
                            <span>{t.restart}<small>{t.restart_hint}</small></span>
                        </button>
                        <SoundButton class="menu-item" />
                        <LanguageSwitch />
                        <button type="button" class="btn menu-item" onclick={leave}>
                            {icon(Icon::Home)}
                            <span>{t.go_home}<small>{t.go_home_hint}</small></span>
                        </button>
                    </div>
                </Dialog>
            }

            if board_left {
                {turn_change(t, &game, send(Action::RestartTurn))}
            }
        </main>
    }
}

fn stat(image: Icon, label: &str, value: Html, class: &'static str) -> Html {
    html! {
        <li class={classes!("info", "stat", class)}>
            <span class="stat-label">{icon(image)}{label}</span>
            <span class="stat-value">{value}</span>
        </li>
    }
}

/// Time mode, between two players.
fn turn_change(t: &Text, game: &GameContext, on_start: Callback<()>) -> Html {
    let name = |i: usize| t.name_or_player(&game.players[i].name, i);
    let last = (game.turn + game.players.len() - 1) % game.players.len();
    let time = clock(game.players[last].time.unwrap_or(0));
    let next = name(game.turn);

    html! {
        <Dialog label={t.next_player} on_close={on_start.clone()}>
            <div class="stack turn-change">
                {avatar(&next, game.turn)}
                <h2 class="title">{(t.now_turn_of)(&next)}</h2>
                <p>{(t.turn_change)(&name(last), &time, &next)}</p>
                <button type="button" class="btn btn-main" onclick={on_start.reform(|_| ())}>
                    {t.start}
                </button>
            </div>
        </Dialog>
    }
}

#[derive(Properties, PartialEq)]
pub struct ClockProps {
    /// Still to come: shows zero.
    pub started_at: i64,
}

#[function_component(Clock)]
pub fn running_clock(ClockProps { started_at }: &ClockProps) -> Html {
    let tick = use_force_update();
    use_effect_with_deps(
        move |_| {
            let interval = Interval::new(200, move || tick.force_update());
            move || drop(interval)
        },
        (),
    );

    html! { {clock((now() - started_at).max(0) / 1000)} }
}
