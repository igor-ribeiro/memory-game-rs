use rules::Mode;
use yew::prelude::*;

use crate::{
    components::game_setup::{
        context::{GameSetupContext, GameSetupField},
        provider::use_game_setup,
    },
    utils::is_option_value,
};

fn get_label(mode: Mode) -> String {
    match mode {
        Mode::Points => "Pontos",
        Mode::Time => "Tempo",
    }
    .to_string()
}

#[function_component(ScoreTypeInput)]
pub fn game_mode_input() -> Html {
    let GameSetupContext { setup, set, .. } = use_game_setup();

    let modes = [Mode::Time, Mode::Points].map(|mode| {
        let set = set.clone();

        let on_set_value = {
            Callback::from(move |_| {
                set.emit(GameSetupField::Score(mode));
            })
        };

        let is_selected = is_option_value(&setup.mode, &mode);

        html! {
            <button
                type="button"
                data-active={is_selected.to_string()}
                onclick={on_set_value}
            >
                {get_label(mode)}
            </button>
        }
    });

    html! {
        <div class="text-center flex flex-col items-center">
            <h2 class="font-bold text-xl">{"Tipo de pontuação"}</h2>
            <div class="btn-group btn-group-responsive">
                {for modes}
            </div>
        </div>
    }
}
