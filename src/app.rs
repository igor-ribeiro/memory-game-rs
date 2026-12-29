use rules::Mode;
use wasm_bindgen::{prelude::Closure, JsCast};
use web_sys::window;
use yew::prelude::*;

use crate::{
    components::{
        game_provider::GameProvider, game_screen::GameScreen, lobby::Lobby,
        names_dialog::NamesDialog, online_enter::OnlineEnter, online_room::OnlineRoom,
        theme_picker::ThemePicker,
    },
    game::Game,
    link::{self, code_in_address},
    online::{self, Problem},
    storage::{
        clear_game, load_game, load_lang, load_names, load_online_name, save_lang, save_names,
    },
    text::{Lang, Language},
    theme::{Theme, THEMES},
};

#[derive(Clone, Copy, PartialEq)]
pub enum Who {
    Alone,
    Group,
    Online,
}

/// What the next game will be.
#[derive(Clone, PartialEq)]
pub struct Setup {
    pub who: Who,
    pub mode: Mode,
    pub theme: &'static Theme,
}

#[derive(Clone, PartialEq)]
enum Screen {
    Lobby,
    Themes,
    Names,
    Game {
        /// Tells one game from the next.
        number: u32,
        /// The one to go on with, after a reload.
        saved: Option<Game>,
    },
    /// To enter or create a room. The problem is why the last one closed.
    OnlineEnter {
        code: String,
        problem: Option<Problem>,
    },
    Room {
        code: String,
        name: String,
    },
}

fn new_game(number: u32) -> Screen {
    Screen::Game {
        number,
        saved: None,
    }
}

/// A room's link opens the room, once this device knows the player's name.
/// Without one, a game that was being played goes on.
fn first_screen() -> Screen {
    let Some(code) = online::server().and_then(|_| code_in_address()) else {
        return load_game().map_or(Screen::Lobby, |game| Screen::Game {
            number: 0,
            saved: Some(game),
        });
    };
    match online::saved_name(&code).unwrap_or_else(load_online_name) {
        name if name.is_empty() => Screen::OnlineEnter {
            code,
            problem: None,
        },
        name => Screen::Room { code, name },
    }
}

/// Everything, in the language of this device.
#[function_component(App)]
pub fn app() -> Html {
    let lang = use_state(|| load_lang().unwrap_or_else(Lang::of_browser));

    use_effect_with_deps(
        |lang| {
            let document = window().unwrap().document().unwrap();
            document.set_title(lang.text().title);
            if let Some(html) = document.document_element() {
                let _ = html.set_attribute("lang", lang.text().tag);
            }
        },
        *lang,
    );

    let language = Language {
        lang: *lang,
        set: Callback::from(move |next| {
            save_lang(next);
            lang.set(next);
        }),
    };

    html! {
        <ContextProvider<Language> context={language}>
            <Screens />
        </ContextProvider<Language>>
    }
}

#[function_component(Screens)]
fn screens() -> Html {
    let screen = use_state(first_screen);
    let setup = use_state(|| match &*screen {
        Screen::Game {
            saved: Some(game), ..
        } => Setup {
            who: if game.players.len() == 1 {
                Who::Alone
            } else {
                Who::Group
            },
            mode: game.mode,
            theme: game.theme,
        },
        _ => Setup {
            who: Who::Alone,
            mode: Mode::Points,
            theme: &THEMES[0],
        },
    });
    // As typed: an empty one is shown as "Jogador 1", in the language of the moment.
    let names = use_state(load_names);

    let go = |to: Screen| {
        let screen = screen.clone();
        Callback::from(move |_: ()| screen.set(to.clone()))
    };
    let on_change = {
        let setup = setup.clone();
        Callback::from(move |next: Setup| setup.set(next))
    };
    let on_theme = |to: Screen| {
        let (setup, screen) = (setup.clone(), screen.clone());
        Callback::from(move |theme: &'static Theme| {
            setup.set(Setup {
                theme,
                ..(*setup).clone()
            });
            screen.set(to.clone());
        })
    };
    let on_start = {
        let (names, screen) = (names.clone(), screen.clone());
        Callback::from(move |next: Vec<String>| {
            save_names(&next);
            names.set(next);
            screen.set(new_game(0));
        })
    };

    // A link pasted over this page only changes the end of the address.
    use_effect_with_deps(
        |_| {
            let listener = Closure::<dyn Fn()>::new(link::reload);
            let window = window().unwrap();
            window
                .add_event_listener_with_callback("hashchange", listener.as_ref().unchecked_ref())
                .unwrap();
            listener.forget();
        },
        (),
    );

    if let Screen::OnlineEnter { code, problem } = &*screen {
        html! {
            <OnlineEnter
                code={code.clone()}
                problem={*problem}
                on_enter={
                    let screen = screen.clone();
                    Callback::from(move |(code, name)| screen.set(Screen::Room { code, name }))
                }
                on_leave={go(Screen::Lobby)}
            />
        }
    } else if let Screen::Room { code, name } = &*screen {
        html! {
            <OnlineRoom
                code={code.clone()}
                name={name.clone()}
                mode={setup.mode}
                theme={setup.theme}
                on_leave={go(Screen::Lobby)}
                on_problem={
                    let (screen, code) = (screen.clone(), code.clone());
                    Callback::from(move |problem| screen.set(Screen::OnlineEnter {
                        code: code.clone(),
                        problem: Some(problem),
                    }))
                }
            />
        }
    } else if let Screen::Game { number, saved } = &*screen {
        let players = if setup.who == Who::Group {
            (*names).clone()
        } else {
            vec![String::new()]
        };

        html! {
            <GameProvider
                key={*number}
                names={players}
                mode={setup.mode}
                theme={setup.theme}
                saved={saved.clone()}
            >
                <GameScreen
                    on_leave={go(Screen::Lobby).reform(|_| clear_game())}
                    on_play_theme={on_theme(new_game(number + 1))}
                />
            </GameProvider>
        }
    } else {
        let play = go(match setup.who {
            Who::Alone => new_game(0),
            Who::Group => Screen::Names,
            Who::Online => Screen::OnlineEnter {
                code: String::new(),
                problem: None,
            },
        });

        html! {
            <>
                <Lobby
                    setup={(*setup).clone()}
                    {on_change}
                    on_themes={go(Screen::Themes)}
                    on_play={play}
                />
                if *screen == Screen::Themes {
                    <ThemePicker
                        selected={setup.theme}
                        on_pick={on_theme(Screen::Lobby)}
                        on_close={go(Screen::Lobby)}
                    />
                }
                if *screen == Screen::Names {
                    <NamesDialog
                        names={(*names).clone()}
                        {on_start}
                        on_close={go(Screen::Lobby)}
                    />
                }
            </>
        }
    }
}
