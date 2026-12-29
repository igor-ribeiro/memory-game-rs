use crate::{
    components::game_setup::{context::GameSetupContext, provider::use_game_setup},
    game::{Game, GameMode, ScoreType, Sound},
    utils::play_sound,
};
use log::info;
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

    let game = use_reducer(|| match setup.score_type {
        Some(ScoreType::Hits { .. }) => match setup.game_mode {
            Some(GameMode::SinglePlayer) => {
                Game::with_single_player_points(setup.theme.unwrap())
            }
            Some(GameMode::MultiPlayer) => Game::with_multi_player_points(setup.theme.unwrap()),
            None => unreachable!("Invalid game mode"),
        },
        Some(ScoreType::Time { .. }) => match setup.game_mode {
            Some(GameMode::SinglePlayer) => Game::with_single_player_time(setup.theme.unwrap()),
            Some(GameMode::MultiPlayer) => Game::with_multi_player_time(setup.theme.unwrap()),
            None => unreachable!("Invalid game mode"),
        },
        None => unreachable!("Invalid score type"),
    });

    let dispatcher = game.dispatcher();

    info!("{:?}", game.game_started);

    use_effect_with_deps(
        |_| {
            play_sound(Sound::Start);
        },
        game.id.clone(),
    );

    use_effect_with_deps(
        |correct_guess| {
            if let Some(correct_guess) = correct_guess {
                play_sound(if *correct_guess {
                    Sound::Success
                } else {
                    Sound::Error
                });
            }
        },
        game.correct_guess,
    );

    use_effect_with_deps(
        move |next_action| {
            let timeout = next_action.clone().map(|next_action| {
                let callback = Closure::<dyn Fn()>::new(move || {
                    dispatcher.dispatch(next_action.action.clone());
                });

                let id = window()
                    .unwrap()
                    .set_timeout_with_callback_and_timeout_and_arguments_0(
                        callback.as_ref().unchecked_ref(),
                        next_action.after_ms,
                    )
                    .unwrap();

                (id, callback)
            });

            // Runs when the action changes and when leaving the game. The callback
            // has to live until here, the timer can't outlive it.
            move || {
                if let Some((id, _callback)) = timeout {
                    window().unwrap().clear_timeout_with_handle(id);
                }
            }
        },
        game.next_action.clone(),
    );

    html! {
        <ContextProvider<GameContext> context={game}>
            {for children.iter() }
        </ContextProvider<GameContext>>
    }
}
