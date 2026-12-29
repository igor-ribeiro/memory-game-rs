use rules::{
    online::{PersonView, View},
    Mode,
};
use yew::prelude::*;

use crate::{
    components::{
        online_room::{is_connected, theme_of},
        results::{theme_after, ResultsPage},
        ui::{avatar, clock, icon, join_names, Icon},
    },
    effects::{use_outcome, Outcome},
    online::{Info, Room},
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
        if person.id == info.you {
            "Você".to_string()
        } else {
            person.name.clone()
        }
    };
    let mut winners: Vec<_> = view
        .people
        .iter()
        .filter(|person| view.winners.contains(&person.id))
        .collect();
    winners.sort_by_key(|person| person.id != info.you); // "Você e Bia"
    let winners: Vec<_> = winners.into_iter().map(name).collect();
    let draw = winners.len() > 1;
    let heading = match winners.as_slice() {
        [] => "Fim de jogo".to_string(),
        [name] => format!("{name} venceu!"),
        _ => "Empate!".to_string(),
    };

    let creator = view
        .people
        .iter()
        .find(|p| Some(&p.id) == info.creator.as_ref());
    let creator = creator.map_or("quem criou", |person| person.name.as_str());
    let here = view.people.iter().filter(|person| !person.away).count();
    let subtitle = if here < 2 {
        "Não tem mais ninguém na sala.".to_string()
    } else if race {
        "A corrida acaba quando alguém acha todos os pares.".to_string()
    } else if draw {
        let winners: Vec<_> = winners.iter().map(String::as_str).collect();
        format!("{} empataram. Que tal desempatar?", join_names(&winners))
    } else if creates {
        "Você começa a revanche quando quiser.".to_string()
    } else {
        format!("{creator} começa a revanche.")
    };

    let ready = view.people.iter().any(|p| p.id == info.you && p.ready);
    let main = {
        let room = room.clone();
        if creates {
            html! {
                <button type="button" class="btn btn-main" disabled={here < 2} onclick={move |_| room.start()}>
                    {icon(Icon::Redo)}{"Revanche"}
                </button>
            }
        } else if ready {
            html! {
                <p class="info waiting-start" role="status">{format!("Esperando {creator} começar")}</p>
            }
        } else {
            html! {
                <button type="button" class="btn btn-main" onclick={move |_| room.ready(true)}>
                    {icon(Icon::Redo)}{"Topo a revanche"}
                </button>
            }
        }
    };

    // Nothing else chosen yet: the creator gets a suggestion.
    let chosen = theme_of(setup).unwrap_or(props.theme);
    let suggest = creates && chosen == props.theme;
    let next = if suggest {
        theme_after(props.theme)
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
            next_label={if suggest { "Sugestão" } else { "Próximo tema da sala" }}
            next_action={suggest.then(|| ("Trocar", format!("para {}", next.name)))}
            {on_theme}
        >
            {ranking(room, info, view, race)}
            <div class={classes!("choices", creates.then_some("choices-three"))}>
                {main}
                if creates {
                    <button type="button" class="btn" onclick={let room = room.clone(); move |_| room.again()}>
                        {icon(Icon::Group)}{"Voltar à sala"}
                    </button>
                }
                <button type="button" class="btn" onclick={props.on_leave.reform(|_| ())}>
                    {icon(Icon::Home)}{"Início"}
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
    match view.winners.as_slice() {
        [winner] if !played || *winner == info.you => Outcome::Win,
        winners if winners.len() > 1 => Outcome::Draw,
        _ => Outcome::Loss,
    }
}

fn ranking(room: &Room, info: &Info, view: &View, race: bool) -> Html {
    // Higher is better. Whoever finished the race is first.
    let rank = |person: &PersonView| {
        (
            person.playing,
            person.finished_ms.is_some(),
            person.pairs_found,
        )
    };
    let mut people: Vec<_> = view.people.iter().enumerate().collect();
    people.sort_by_key(|(_, person)| std::cmp::Reverse(rank(person)));

    html! {
        <ol class="ranking">
            {for people.iter().map(|(i, person)| {
                let place = 1 + people.iter().filter(|(_, other)| rank(other) > rank(person)).count();
                let ready = room.is_ready(person);
                let state = match (person.away, is_connected(info, person), ready) {
                    (true, ..) => "Saiu da sala",
                    (_, false, _) => "Voltando…",
                    (.., true) => "Topou",
                    (.., false) => "Decidindo…",
                };
                let (value, unit) = match person.finished_ms.filter(|_| race) {
                    Some(ms) => (clock(ms / 1000), "min"),
                    None if !person.playing => ("–".to_string(), ""),
                    None if person.pairs_found == 1 => ("1".to_string(), "par"),
                    None => (person.pairs_found.to_string(), "pares"),
                };

                html! {
                    <li
                        key={person.id.clone()}
                        class="info ranking-row"
                        data-active={view.winners.contains(&person.id).to_string()}
                    >
                        <span class="ranking-place">
                            if person.playing {
                                {format!("{place}º")}
                            }
                        </span>
                        {avatar(&person.name, *i)}
                        <span class="player-name">
                            {if person.id == info.you { "Você" } else { &person.name }}
                        </span>
                        <span class="player-state">
                            if state == "Topou" {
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
