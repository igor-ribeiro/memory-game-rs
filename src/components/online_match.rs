use gloo_timers::callback::{Interval, Timeout};
use rules::{online::Phase, Mode};
use yew::prelude::*;

use crate::{
    components::{
        board::{Board, CardFace, Finder},
        game_screen::{Clock, BOARD_DONE_MS},
        online_results::OnlineResults,
        online_room::is_connected,
        sound_button::SoundButton,
        ui::{avatar, clock, icon, Icon},
    },
    effects::{use_countdown, use_effects, Snapshot},
    game::now,
    online::Room,
    theme::Theme,
};

#[derive(Properties, PartialEq)]
pub struct Props {
    pub room: Room,
    /// Of the cards on the board.
    pub theme: &'static Theme,
    pub on_leave: Callback<()>,
}

/// A match and its results.
#[function_component(OnlineMatch)]
pub fn online_match(props: &Props) -> Html {
    let view = props.room.view.as_ref();
    let over = view.is_some_and(|view| view.phase == Phase::Over);
    // Coming back after the match goes straight to its results.
    let board_left = use_state(|| over);

    use_effect_with_deps(
        {
            let board_left = board_left.clone();
            move |over: &bool| {
                if !*over {
                    board_left.set(false);
                }
                let timeout =
                    over.then(|| Timeout::new(BOARD_DONE_MS, move || board_left.set(true)));
                move || drop(timeout)
            }
        },
        over,
    );

    let found = view.map_or(0, |view| view.found.iter().filter(|found| **found).count());
    let you = props.room.info.as_ref().map(|info| &info.you);
    use_effects(
        view.zip(you)
            .filter(|_| !(over && *board_left)) // the results: a rematch deals again
            .and_then(|(view, you)| Snapshot::online(view, you)),
    );

    let (Some(info), Some(view), Some(played)) = (
        &props.room.info,
        view,
        view.and_then(|view| view.played.as_ref()),
    ) else {
        return html! {};
    };

    if over && *board_left {
        return html! {
            <OnlineResults
                room={props.room.clone()}
                theme={props.theme}
                on_leave={props.on_leave.clone()}
            />
        };
    }

    let race = played.mode == Mode::Time;
    let spying = found == 0 && !view.cards.is_empty() && !view.cards.contains(&None);
    let watching = !view.people.iter().any(|p| p.id == info.you && p.playing);
    let your_turn = view.turn.as_ref() == Some(&info.you);
    // On this device's clock.
    let starts_at = view.starts_at.map(|at| at - props.room.clock_offset as i64);
    let finished_ms = view.people.iter().find_map(|person| person.finished_ms);

    let title = match (starts_at, finished_ms) {
        (Some(_), Some(ms)) => html! { {clock(ms / 1000)} },
        (Some(started_at), None) => html! { <Clock {started_at} /> },
        (None, _) if your_turn => html! { {"Sua vez"} },
        (None, _) => {
            let turn = view
                .people
                .iter()
                .find(|p| Some(&p.id) == view.turn.as_ref());
            html! { {turn.map_or("Fim".to_string(), |person| format!("Vez de {}", person.name))} }
        }
    };
    let subtitle = if watching {
        html! { {"Você entra na próxima partida"} }
    } else if spying {
        html! { {"Espiando as cartas"} }
    } else if race {
        // One line on a phone too: another one would move the board when the bar changes.
        html! { <>{"Todos "}<span class="only-wide">{"ao mesmo tempo"}</span><span class="only-compact">{"juntos"}</span></> }
    } else {
        html! { {format!("{} de {} pares", found / 2, played.pairs)} }
    };

    let tiles = view
        .people
        .iter()
        .enumerate()
        .filter(|(_, person)| person.playing)
        .map(|(i, person)| {
            let you = person.id == info.you;
            let here = is_connected(info, person);
            let active = if race { you } else { view.turn.as_ref() == Some(&person.id) };
            let state = match (person.away, here) {
                (true, _) => "Saiu".to_string(),
                (_, false) => "Voltando…".to_string(),
                _ if race => format!("{} de {}", person.pairs_found, played.pairs),
                _ if active => "Jogando".to_string(),
                _ => "Esperando".to_string(),
            };

            html! {
                <li
                    key={person.id.clone()}
                    class="info player"
                    data-active={active.to_string()}
                    data-here={here.to_string()}
                >
                    {avatar(&person.name, i)}
                    <span class="player-name">{if you { "Você" } else { &person.name }}</span>
                    <span class="player-state">{state}</span>
                    <span class="player-value" data-score={active.then_some("")}>{person.pairs_found}</span>
                    if race {
                        <span class="player-progress" aria-hidden="true">
                            <span style={format!("width: {}%", person.pairs_found * 100 / played.pairs)}></span>
                        </span>
                    }
                </li>
            }
        });

    let cards: Vec<_> = view
        .cards
        .iter()
        .zip(&view.found)
        .map(|(value, found)| CardFace {
            value: *value,
            flipped: value.is_some(),
            found: *found,
        })
        .collect();
    let place = |id: &String| view.people.iter().position(|person| person.id == *id);
    let finders: Vec<_> = view
        .found_by
        .iter()
        .map(|id| {
            // Whoever left the room has no place, and no color.
            let player = place(id.as_ref()?)?;
            Some(Finder {
                name: view.people[player].name.clone(),
                player,
            })
        })
        .collect();
    let on_flip = {
        let room = props.room.clone();
        let allowed = !watching && (race || your_turn);
        Callback::from(move |card| {
            if allowed {
                room.flip(card);
            }
        })
    };

    let spy_button = |label: &'static str, class: &'static str| {
        let room = props.room.clone();
        html! {
            <button
                type="button"
                class={classes!("btn", class, view.can_spy.then_some("btn-yellow"))}
                disabled={!view.can_spy}
                onclick={move |_| room.spy()}
            >
                {icon(Icon::Eye)}{label}
            </button>
        }
    };

    html! {
        <main class={classes!("game", "game-online", race.then_some("game-race"))}>
            <div class="game-bar"></div>
            <div class="game-title">
                // The clock would be read out every second.
                <h1 role={(!race).then_some("status")}>{title}</h1>
                <p>{subtitle}</p>
            </div>
            <ul class="game-tiles">{for tiles}</ul>
            if cards.is_empty() {
                <div class="board">
                    <p class="info watching">{"A corrida já começou. Você entra na próxima partida."}</p>
                </div>
            } else {
                <Board theme={props.theme} {cards} done={over} {finders} player={view.turn.as_ref().and_then(place)} {on_flip} />
            }
            <div class="game-actions">
                if !watching {
                    {spy_button("Espiar as cartas", "only-wide")}
                }
                <button
                    type="button"
                    class={classes!("btn", view.can_spy.then_some("only-wide"))}
                    onclick={props.on_leave.reform(|_| ())}
                >
                    {icon(Icon::Back)}{"Sair"}
                </button>
                <SoundButton class="only-wide" />
                // Three do not fit beside the clock.
                if view.can_spy {
                    {spy_button("Espiar", "only-compact")}
                    <button
                        type="button"
                        class="btn btn-icon only-compact"
                        aria-label="Sair"
                        onclick={props.on_leave.reform(|_| ())}
                    >
                        {icon(Icon::Back)}
                    </button>
                } else {
                    <SoundButton icon_only=true class="only-compact" />
                }
            </div>
            if let Some(starts_at) = starts_at {
                <Countdown {starts_at} />
            }
        </main>
    }
}

#[derive(Properties, PartialEq)]
struct CountdownProps {
    starts_at: i64,
}

/// Covers the board until the race begins.
#[function_component(Countdown)]
fn countdown(props: &CountdownProps) -> Html {
    let tick = use_force_update();
    let left = props.starts_at - now();
    let waiting = left > 0;
    use_countdown((left.max(0) as u32).div_ceil(1000));

    use_effect_with_deps(
        move |waiting: &bool| {
            let interval = waiting.then(|| Interval::new(100, move || tick.force_update()));
            move || drop(interval)
        },
        waiting,
    );

    if !waiting {
        return html! {};
    }
    html! {
        <div class="countdown" role="status">
            <span class="sr-only">{"A corrida começa em "}</span>
            <span class="countdown-number">{(left + 999) / 1000}</span>
            <span class="tag">{"As cartas são iguais para todos"}</span>
        </div>
    }
}
