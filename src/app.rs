use rules::Mode;
use yew::prelude::*;

use crate::{
    components::{
        game_provider::GameProvider,
        game_screen::GameScreen,
        lobby::Lobby,
        names_dialog::{default_name, NamesDialog},
        sounds::Sounds,
        theme_picker::ThemePicker,
    },
    storage::{load_names, save_names},
    theme::{Theme, THEMES},
};

/// What the next game will be.
#[derive(Clone, PartialEq)]
pub struct Setup {
    pub group: bool,
    pub mode: Mode,
    pub theme: &'static Theme,
}

#[derive(Clone, Copy, PartialEq)]
enum Screen {
    Lobby,
    Themes,
    Names,
    /// The number tells one game from the next.
    Game(u32),
}

#[function_component(App)]
pub fn app() -> Html {
    let setup = use_state(|| Setup {
        group: false,
        mode: Mode::Points,
        theme: &THEMES[0],
    });
    // As typed: an empty one is shown as "Jogador 1".
    let names = use_state(load_names);
    let screen = use_state(|| Screen::Lobby);

    let go = |to: Screen| {
        let screen = screen.clone();
        Callback::from(move |_: ()| screen.set(to))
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
            screen.set(to);
        })
    };
    let on_start = {
        let (names, screen) = (names.clone(), screen.clone());
        Callback::from(move |next: Vec<String>| {
            save_names(&next);
            names.set(next);
            screen.set(Screen::Game(0));
        })
    };

    let content = if let Screen::Game(number) = *screen {
        let players = if setup.group {
            names
                .iter()
                .enumerate()
                .map(|(i, name)| match name.as_str() {
                    "" => default_name(i),
                    name => name.to_string(),
                })
                .collect()
        } else {
            vec!["Você".to_string()]
        };

        html! {
            <GameProvider key={number} names={players} mode={setup.mode} theme={setup.theme}>
                <GameScreen
                    on_leave={go(Screen::Lobby)}
                    on_play_theme={on_theme(Screen::Game(number + 1))}
                />
            </GameProvider>
        }
    } else {
        let play = go(if setup.group {
            Screen::Names
        } else {
            Screen::Game(0)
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
    };

    html! {
        <>
            <Sounds />
            {content}
        </>
    }
}
