use rules::{
    online::{PersonView, Phase, Setup, MAX_PLAYERS},
    Mode,
};
use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;

use crate::{
    components::{
        language_switch::LanguageSwitch,
        local_dialog::LocalDialog,
        new_version::NewVersion,
        online_enter::code_boxes,
        online_match::OnlineMatch,
        theme_picker::ThemePicker,
        ui::{avatar, faces, icon, Dialog, Icon},
    },
    link,
    online::{use_room, Info, Link, Problem, Room},
    text::{use_text, Text},
    theme::{Theme, THEMES},
};

/// `None`: this page is older than the theme.
pub fn theme_of(setup: &Setup) -> Option<&'static Theme> {
    THEMES
        .iter()
        .find(|theme| theme.id == setup.theme && theme.pairs as usize == setup.pairs)
}

pub fn is_connected(info: &Info, person: &PersonView) -> bool {
    let seat = info.seats.iter().find(|seat| seat.id == person.device());
    !person.away && seat.is_some_and(|seat| seat.connected)
}

#[derive(Properties, PartialEq)]
pub struct Props {
    pub code: String,
    pub name: String,
    /// What a new room starts with.
    pub mode: Mode,
    pub theme: &'static Theme,
    pub on_leave: Callback<()>,
    pub on_problem: Callback<Problem>,
}

/// In the room for as long as it is rendered.
#[function_component(OnlineRoom)]
pub fn online_room(props: &Props) -> Html {
    let t = use_text();
    let room = use_room(props.code.clone().into(), props.name.clone().into());

    use_effect_with_deps(
        |code| {
            link::set_address(code);
            || link::set_address("")
        },
        props.code.clone(),
    );

    let closed = (room.link == Link::Closed).then_some(room.problem);
    use_effect_with_deps(
        {
            let (on_leave, on_problem) = (props.on_leave.clone(), props.on_problem.clone());
            move |closed: &Option<Option<Problem>>| match closed {
                None | Some(Some(Problem::Elsewhere)) => {}
                Some(Some(problem)) => on_problem.emit(*problem),
                Some(None) => on_leave.emit(()),
            }
        },
        closed,
    );

    // A new room has nothing chosen yet.
    let choose = room.link == Link::Open
        && room.info.as_ref().is_some_and(Info::is_creator)
        && room.view.as_ref().is_some_and(|view| view.setup.is_none());
    use_effect_with_deps(
        {
            let (room, mode, theme) = (room.clone(), props.mode, props.theme);
            move |choose: &bool| {
                if *choose {
                    room.setup(mode, theme);
                }
            }
        },
        choose,
    );

    let on_leave = {
        let (room, on_leave) = (room.clone(), props.on_leave.clone());
        Callback::from(move |_: ()| {
            room.leave();
            on_leave.emit(());
        })
    };
    let retry = {
        let room = room.clone();
        move |_| room.retry()
    };

    let screen = match (&room.info, &room.view) {
        (Some(_), Some(view)) => {
            let played = view.played.as_ref().map(theme_of);
            match (view.phase, played) {
                (_, Some(None)) => html! {
                    <>
                        <NewVersion known=true />
                        {waiting(t, t.reload, t.reload_hint, &on_leave)}
                    </>
                },
                (Phase::Lobby, _) | (_, None) => html! {
                    <RoomLobby room={room.clone()} code={props.code.clone()} on_leave={on_leave.clone()} />
                },
                (_, Some(Some(theme))) => html! {
                    <OnlineMatch room={room.clone()} {theme} on_leave={on_leave.clone()} />
                },
            }
        }
        _ => waiting(t, t.entering, &props.code, &on_leave),
    };

    let lost = room.info.is_some() && matches!(room.link, Link::Lost | Link::Connecting);
    let elsewhere = closed == Some(Some(Problem::Elsewhere));

    html! {
        <>
            {screen}
            if lost || elsewhere {
                <Dialog label={t.lost} on_close={Callback::noop()}>
                    <div class="stack lost">
                        <span class="lost-icon">{icon(Icon::Off)}</span>
                        if lost {
                            <h2 class="title">{t.lost_title}</h2>
                            <p>{t.lost_hint}</p>
                            <button type="button" class="btn btn-main" onclick={retry}>{t.try_now}</button>
                        } else {
                            <h2 class="title">{t.elsewhere}</h2>
                            <p>{t.elsewhere_hint}</p>
                            <button type="button" class="btn btn-main" onclick={retry}>{t.play_here}</button>
                        }
                        <button type="button" class="btn" onclick={on_leave.reform(|_| ())}>
                            {t.leave_room}
                        </button>
                    </div>
                </Dialog>
            }
        </>
    }
}

fn waiting(t: &Text, title: &str, detail: &str, on_leave: &Callback<()>) -> Html {
    html! {
        <main class="online">
            <section class="panel online-wait" role="status">
                <h1 class="title">{title}</h1>
                <p>{detail}</p>
                <button type="button" class="btn" onclick={on_leave.reform(|_| ())}>
                    {icon(Icon::Back)}{t.leave}
                </button>
            </section>
        </main>
    }
}

#[derive(Properties, PartialEq)]
struct LobbyProps {
    room: Room,
    code: String,
    on_leave: Callback<()>,
}

/// Before the first match.
#[function_component(RoomLobby)]
fn room_lobby(props: &LobbyProps) -> Html {
    let t = use_text();
    let room = &props.room;
    let picking = use_state(|| false);
    let adding = use_state(|| false);
    // If the link was copied, once asked.
    let invite = use_state(|| None);

    let (Some(info), Some(view)) = (&room.info, &room.view) else {
        return html! {};
    };
    let creates = info.is_creator();
    let creator = view
        .people
        .iter()
        .find(|p| Some(&p.id) == info.creator.as_ref());
    let creator = creator.map_or(t.the_host, |person| person.name.as_str());

    let is_here = |person: &PersonView| room.is_ready(person) && is_connected(info, person);
    // Whoever left during the last match holds nobody up. The server frees the place soon.
    let staying: Vec<_> = view.people.iter().filter(|person| !person.away).collect();
    let alone = staying.iter().filter(|p| p.with.is_none()).count() < 2;
    let missing: Vec<_> = staying
        .iter()
        .filter(|person| !is_here(person))
        .map(|person| person.name.as_str())
        .collect();
    let you_ready = view.people.iter().any(|p| p.id == info.you && p.ready);

    let people = view.people.iter().enumerate().map(|(i, person)| {
        let you = person.id == info.you;
        let yours = info.is_here(person) && !you;
        let host = view
            .people
            .iter()
            .find(|p| Some(&p.id) == person.with.as_ref());
        let state = match (is_connected(info, person), room.is_ready(person)) {
            _ if person.away => t.left,
            (true, _) if yours => t.on_this_device,
            (false, _) if you => t.you_reconnecting,
            (false, _) => t.reconnecting,
            (true, true) if you => t.you_ready,
            (true, true) => t.ready,
            (true, false) if you => t.you_not_ready,
            (true, false) => t.not_ready,
        };
        let remove = {
            let (room, id, local) = (room.clone(), person.id.clone(), person.with.is_some());
            move |_| {
                if local {
                    room.remove_local(id.clone())
                } else {
                    room.remove(&id)
                }
            }
        };
        let state = match host.filter(|_| !yours && is_connected(info, person)) {
            Some(host) => (t.with_player)(&host.name),
            None => state.to_string(),
        };

        html! {
            <li key={person.id.clone()} class="info seat" data-here={is_here(person).to_string()}>
                {avatar(&person.name, i)}
                <span class="player-name">{&person.name}</span>
                <span class="player-state">
                    if is_here(person) {
                        {icon(Icon::Check)}
                    }
                    {state}
                </span>
                if yours || (creates && !you) {
                    <button
                        type="button"
                        class="btn btn-icon"
                        aria-label={(t.remove_from_room)(&person.name)}
                        onclick={remove}
                    >
                        {icon(Icon::Close)}
                    </button>
                }
            </li>
        }
    });
    let places = view.people.len()..MAX_PLAYERS;
    let free = places.clone().skip(1).map(|_| {
        html! { <li class="info seat" data-here="false"><span>{t.free_place}</span></li> }
    });
    let add = (!places.is_empty()).then(|| {
        let adding = adding.clone();
        html! {
            <li key="add" class="seat-add">
                <button type="button" class="btn" onclick={move |_| adding.set(true)}>
                    {icon(Icon::Plus)}{t.add_on_this_device}
                </button>
            </li>
        }
    });
    let teams = view
        .setup
        .as_ref()
        .is_some_and(|setup| setup.mode == Mode::Time)
        && view.people.iter().any(|person| person.with.is_some());

    let copy = {
        let (invite, code) = (invite.clone(), props.code.clone());
        move |_| {
            let (invite, code) = (invite.clone(), code.clone());
            spawn_local(async move {
                let copied = link::copy(&link::room_link(&code)).await;
                invite.set(Some(copied));
            });
        }
    };
    let share = {
        let code = props.code.clone();
        move |_| {
            let link = link::room_link(&code);
            spawn_local(async move { link::share(&link, t.title).await });
        }
    };
    let shares = link::can_share();

    let main = {
        let room = room.clone();
        if creates {
            let label = match (alone, missing.is_empty()) {
                (true, _) => t.waiting_anyone.to_string(),
                (_, false) if missing.len() > 2 => (t.waiting_people)(missing.len()),
                (_, false) => (t.waiting_for)(&t.names(&missing)),
                (_, true) => t.start.to_string(),
            };
            let disabled = alone || !missing.is_empty() || view.setup.is_none();
            html! {
                <button type="button" class="btn btn-main" {disabled} onclick={move |_| room.start()}>
                    {label}
                </button>
            }
        } else {
            html! {
                <div class="room-ready">
                    <button
                        type="button"
                        class={classes!("btn", (!you_ready).then_some("btn-main"))}
                        onclick={move |_| room.ready(!you_ready)}
                    >
                        {if you_ready { t.i_am_not_ready } else { t.i_am_ready }}
                    </button>
                    if you_ready {
                        <p role="status">{(t.waiting_start)(creator)}</p>
                    }
                </div>
            }
        }
    };

    let theme = view.setup.as_ref().and_then(theme_of);
    let choice = view.setup.as_ref().zip(theme).map(|(setup, theme)| {
        let option = |label: &str, image: Icon, mode: Mode| {
            let room = room.clone();
            html! {
                <button
                    type="button"
                    aria-pressed={(setup.mode == mode).to_string()}
                    onclick={move |_| room.setup(mode, theme)}
                >
                    {icon(image)}{label}
                </button>
            }
        };
        let mode = match setup.mode {
            Mode::Points => t.points_mode,
            Mode::Time => t.time_mode,
        };
        let open = {
            let picking = picking.clone();
            move |_| picking.set(true)
        };

        html! {
            <>
                <div class="room-theme">
                    <span class="hand" aria-hidden="true">{faces(theme, 3)}</span>
                    <div role="status">
                        <h2>{theme.name(t.lang)}</h2>
                        <p>{format!("{}, {mode}", (t.pairs)(theme.pairs as i64))}</p>
                    </div>
                    if creates {
                        <button type="button" class="btn" aria-label={t.change_theme} onclick={open}>
                            {t.change}
                        </button>
                    }
                </div>
                if creates {
                    <div class="segments" role="group" aria-label={t.scoring}>
                        {option(t.points, Icon::Star, Mode::Points)}
                        {option(t.time, Icon::Clock, Mode::Time)}
                    </div>
                }
            </>
        }
    });
    let picker = view
        .setup
        .as_ref()
        .zip(theme)
        .filter(|_| *picking && creates);

    html! {
        <>
        <NewVersion />
        <main class="online room">
            <header class="online-header">
                <button type="button" class="btn" aria-label={t.leave_room} onclick={props.on_leave.reform(|_| ())}>
                    {icon(Icon::Back)}<span class="only-wide">{t.leave}</span>
                </button>
                <h1>{if creates { t.your_room.to_string() } else { (t.room_of)(creator) }}</h1>
                <LanguageSwitch />
            </header>

            <div class="panel room-panel">
                <section class="room-code">
                    <h2>{t.room_code}</h2>
                    <span class="sr-only">
                        {props.code.chars().map(String::from).collect::<Vec<_>>().join(" ")}
                    </span>
                    {code_boxes(&props.code)}
                    <p>{t.link_hint}</p>
                    <div class="room-invite">
                        if shares {
                            <button type="button" class="btn btn-yellow" onclick={share}>
                                {icon(Icon::Share)}{t.send}<span class="only-wide">{t.send_invite}</span>
                            </button>
                        }
                        <button type="button" class={classes!("btn", (!shares).then_some("btn-yellow"))} onclick={copy}>
                            {icon(Icon::Copy)}{t.copy_link}
                        </button>
                    </div>
                    <p class="room-copied" role="status">{match *invite {
                        None => "",
                        Some(true) => t.copied,
                        Some(false) => t.not_copied,
                    }}</p>
                </section>
                <section class="room-people">
                    <div class="room-people-title">
                        <h2>{t.in_the_room}</h2>
                        <span role="status">
                            if staying.len() > 1 {
                                {(t.ready_of)(staying.len() - missing.len(), staying.len())}
                            }
                        </span>
                    </div>
                    <ul>{for people}{for add}{for free}</ul>
                    if teams {
                        <p role="status">{t.teams_hint}</p>
                    }
                </section>
            </div>

            <footer class="room-setup">
                {choice}
                {main}
            </footer>

            if *adding {
                <LocalDialog
                    taken={view.people.iter().map(|person| person.name.clone()).collect::<Vec<_>>()}
                    on_add={
                        let (room, adding) = (room.clone(), adding.clone());
                        Callback::from(move |name| {
                            room.add_local(name);
                            adding.set(false);
                        })
                    }
                    on_close={
                        let adding = adding.clone();
                        Callback::from(move |_| adding.set(false))
                    }
                />
            }
            if let Some((setup, selected)) = picker {
                <ThemePicker
                    {selected}
                    on_pick={
                        let (room, picking, mode) = (room.clone(), picking.clone(), setup.mode);
                        Callback::from(move |theme| {
                            room.setup(mode, theme);
                            picking.set(false);
                        })
                    }
                    on_close={
                        let picking = picking.clone();
                        Callback::from(move |_| picking.set(false))
                    }
                />
            }
        </main>
        </>
    }
}
