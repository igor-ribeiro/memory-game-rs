use crate::{
    game::{now, Game, Sound},
    theme::Theme,
    utils::play_sound,
};
use rules::{local::Action, Mode};
use wasm_bindgen::{prelude::Closure, JsCast};
use web_sys::window;
use yew::prelude::*;

pub type GameContext = UseReducerHandle<Game>;

#[derive(Properties, PartialEq)]
pub struct Props {
    /// For 1 to 4 players. A different game needs a different `key`.
    pub names: Vec<String>,
    pub mode: Mode,
    pub theme: &'static Theme,
    pub children: Children,
}

#[function_component(GameProvider)]
pub fn game_provider(props: &Props) -> Html {
    let game = use_reducer(|| Game::new(props.names.clone(), props.mode, props.theme));

    let dispatcher = game.dispatcher();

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
            {for props.children.iter()}
        </ContextProvider<GameContext>>
    }
}
