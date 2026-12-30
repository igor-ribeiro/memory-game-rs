use rules::{
    online::{PersonView, View},
    Mode,
};
use yew::prelude::*;

use crate::{
    components::{
        online_room::{is_connected, theme_of},
        results::{theme_after, ResultsPage},
        ui::{avatar, clock, icon, Icon},
    },
    effects::{use_outcome, Outcome},
    online::{Info, Room},
    text::{use_text, Text},
    theme::Theme,
};

#[derive(Properties, PartialEq)]
pub struct Props {
    pub room: Room,
    /// Of the match that ended.
    pub theme: &'static Theme,
    pub on_leave: Callback<()>,
}

#[function_component(OnlineResults)]
pub fn online_results(props: &Props) -> Html {
    let t = use_text();
    let room = &props.room;
    use_outcome(outcome(room));

    let (Some(info), Some(view)) = (&room.info, &room.view) else {
        return html! {};
    };
    let (Some(setup), Some(played)) = (&view.setup, &view.played) else {
        return html! {};
    };
    let creates = info.is_creator();
    let race = played.mode == Mode::Time;

    let name = |person: &PersonView| {
        if race {
            info.team(t, view, person)
        } else {
            info.name(t, view, person)
        }
    };
    let mut winners: Vec<_> = view
        .people
        .iter()
        .filter(|person| view.winners.contains(&person.id))
        .collect();
    winners.sort_by_key(|person| !info.is_here(person)); // "Você e Bia"
    let winners: Vec<_> = winners.into_iter().map(name).collect();
    let draw = winners.len() > 1;
    let heading = match winners.as_slice() {
        [] => t.game_over.to_string(),
        [names]
            if race
                && view
                    .people
                    .iter()
                    .any(|p| p.with.as_ref() == view.winners.first()) =>
        {
            (t.team_won)(names)
        }
        [name] => (t.won)(name),
        _ => t.draw.to_string(),
    };

    let creator = view
        .people
        .iter()
        .find(|p| Some(&p.id) == info.creator.as_ref());
    let creator = creator.map_or(t.the_host, |person| person.name.as_str());
    // Devices: one alone can't have a rematch.
    let here = view.people.iter().filter(|p| !p.away && p.with.is_none());
    let here = here.count();
    let subtitle = if here < 2 {
        t.nobody_here.to_string()
    } else if race {
        t.race_ends.to_string()
    } else if draw {
        let winners: Vec<_> = winners.iter().map(String::as_str).collect();
        (t.tied)(&t.names(&winners))
    } else if creates {
        t.you_start_rematch.to_string()
    } else {
        (t.starts_rematch)(creator)
    };

    let ready = view.people.iter().any(|p| p.id == info.you && p.ready);
    let main = {
        let room = room.clone();
        if creates {
            html! {
                <button type="button" class="btn btn-main" disabled={here < 2} onclick={move |_| room.start()}>
                    {icon(Icon::Redo)}{t.rematch}
                </button>
            }
        } else if ready {
            html! {
                <p class="info waiting-start" role="status">{(t.waiting_start)(creator)}</p>
            }
        } else {
            html! {
                <button type="button" class="btn btn-main" onclick={move |_| room.ready(true)}>
                    {icon(Icon::Redo)}{t.accept_rematch}
                </button>
            }
        }
    };

    // Nothing else chosen yet: the creator gets a suggestion.
    let chosen = theme_of(setup).unwrap_or(props.theme);
    let suggest = creates && chosen == props.theme;
    let next = if suggest {
        theme_after(props.theme, t.lang)
    } else {
        chosen
    };
    let on_theme = creates.then(|| {
        let (room, mode) = (room.clone(), setup.mode);
        Callback::from(move |theme: &'static Theme| room.setup(mode, theme))
    });

    html! {
        <ResultsPage
            {heading}
            {subtitle}
            confetti={!draw}
            theme={chosen}
            {next}
            next_label={if suggest { t.suggestion } else { t.next_theme }}
            next_action={suggest.then(|| (t.change, (t.change_to)(next.name(t.lang))))}
            {on_theme}
        >
            {ranking(t, room, info, view, race)}
            <div class={classes!("choices", creates.then_some("choices-three"))}>
                {main}
                if creates {
                    <button type="button" class="btn" onclick={let room = room.clone(); move |_| room.again()}>
                        {icon(Icon::Group)}{t.back_to_room}
                    </button>
                }
                <button type="button" class="btn" onclick={props.on_leave.reform(|_| ())}>
                    {icon(Icon::Home)}{t.home}
                </button>
            </div>
        </ResultsPage>
    }
}

/// For this person. Whoever only watched celebrates the winner.
fn outcome(room: &Room) -> Outcome {
    let (Some(info), Some(view)) = (&room.info, &room.view) else {
        return Outcome::Draw;
    };
    let played = view.people.iter().any(|p| p.id == info.you && p.playing);
    let here = |id: &String| view.people.iter().any(|p| p.id == *id && info.is_here(p));
    match view.winners.as_slice() {
        [winner] if !played || here(winner) => Outcome::Win,
        winners if winners.len() > 1 => Outcome::Draw,
        _ => Outcome::Loss,
    }
}

fn ranking(t: &Text, room: &Room, info: &Info, view: &View, race: bool) -> Html {
    // Higher is better. Whoever finished the race is first.
    let rank = |person: &PersonView| {
        (
            person.playing,
            person.finished_ms.is_some(),
            person.pairs_found,
        )
    };
    let people = view.people.iter().enumerate();
    // Of a team, one line.
    let mut people: Vec<_> = people
        .filter(|(_, person)| !race || person.with.is_none())
        .collect();
    people.sort_by_key(|(_, person)| std::cmp::Reverse(rank(person)));

    html! {
        <ol class="ranking">
            {for people.iter().map(|(i, person)| {
                let place = 1 + people.iter().filter(|(_, other)| rank(other) > rank(person)).count();
                let ready = room.is_ready(person);
                let state = match (person.away, is_connected(info, person), ready) {
                    (true, ..) => t.left_room,
                    (_, false, _) => t.reconnecting,
                    (.., true) => t.accepted,
                    (.., false) => t.deciding,
                };
                let (value, unit) = match person.finished_ms.filter(|_| race) {
                    Some(ms) => (clock(ms / 1000), t.minutes),
                    None if !person.playing => ("–".to_string(), ""),
                    None => (person.pairs_found.to_string(), (t.pair_unit)(person.pairs_found)),
                };

                html! {
                    <li
                        key={person.id.clone()}
                        class="info ranking-row"
                        data-active={view.winners.contains(&person.id).to_string()}
                    >
                        <span class="ranking-place">
                            if person.playing {
                                {(t.place)(place)}
                            }
                        </span>
                        {avatar(&person.name, *i)}
                        <span class="player-name">
                            {if race { info.team(t, view, person) } else { info.name(t, view, person) }}
                        </span>
                        <span class="player-state">
                            if state == t.accepted {
                                {icon(Icon::Check)}
                            }
                            {state}
                        </span>
                        <span class="player-value">{value}</span>
                        <span class="ranking-unit">{unit}</span>
                    </li>
                }
            })}
        </ol>
    }
}
