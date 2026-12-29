use crate::{
    components::game_setup::{context::GameSetupContext, provider::use_game_setup},
    game::{now, Game, GameMode, Sound},
    utils::play_sound,
};
use log::info;
use rules::local::Action;
use wasm_bindgen::{prelude::Closure, JsCast};
use web_sys::window;
use yew::prelude::*;

pub type GameContext = UseReducerHandle<Game>;

#[derive(Properties, PartialEq)]
pub struct Props {
    pub children: Children,
}

#[function_component(GameProvider)]
pub fn game_provider(Props { children }: &Props) -> Html {
    let GameSetupContext { setup, .. } = use_game_setup();

    let game = use_reducer(|| {
        let players = match setup.game_mode.expect("a game mode") {
            GameMode::SinglePlayer => 1,
            GameMode::MultiPlayer => 2,
        };

        Game::new(
            (1..=players).map(|n| format!("Jogador {n}")).collect(),
            setup.mode.expect("a score type"),
            setup.theme.expect("a theme"),
        )
    });

    let dispatcher = game.dispatcher();

    info!("{:?}", game.started);

    use_effect_with_deps(
        |_| {
            play_sound(Sound::Start);
        },
        game.shuffles,
    );

    use_effect_with_deps(
        |last_guess| {
            if let Some(correct_guess) = last_guess {
                play_sound(if *correct_guess {
                    Sound::Success
                } else {
                    Sound::Error
                });
            }
        },
        game.last_guess,
    );

    use_effect_with_deps(
        move |time_up_at| {
            let timeout = time_up_at.map(|time_up_at| {
                let callback = Closure::<dyn Fn()>::new(move || {
                    dispatcher.dispatch(Action::TimeUp);
                });

                let id = window()
                    .unwrap()
                    .set_timeout_with_callback_and_timeout_and_arguments_0(
                        callback.as_ref().unchecked_ref(),
                        (time_up_at - now()) as i32,
                    )
                    .unwrap();

                (id, callback)
            });

            // Runs when the time changes and when leaving the game. The callback
            // has to live until here, the timer can't outlive it.
            move || {
                if let Some((id, _callback)) = timeout {
                    window().unwrap().clear_timeout_with_handle(id);
                }
            }
        },
        game.time_up_at(),
    );

    html! {
        <ContextProvider<GameContext> context={game}>
            {for children.iter() }
        </ContextProvider<GameContext>>
    }
}
