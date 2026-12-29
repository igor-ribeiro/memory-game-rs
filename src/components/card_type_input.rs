use yew::prelude::*;

use crate::{
    components::game_setup::{
        context::{GameSetupContext, GameSetupField},
        provider::use_game_setup,
    },
    theme::THEMES,
    utils::is_option_value,
};

#[function_component(CardTypeInput)]
pub fn game_mode_input() -> Html {
    let GameSetupContext { setup, set, .. } = use_game_setup();

    let themes = THEMES.iter().map(|theme| {
        let set = set.clone();

        let on_set_value = {
            Callback::from(move |_| {
                set.emit(GameSetupField::Theme(theme));
            })
        };

        let is_selected = is_option_value(&setup.theme, &theme);

        html! {
            <button
                type="button"
                data-active={is_selected.to_string()}
                onclick={on_set_value}
            >
                {theme.name}
            </button>
        }
    });

    html! {
        <div class="text-center flex flex-col items-center">
            <h2 class="font-bold text-xl">{"Tipo de cartas"}</h2>
            <div class="btn-group btn-group-responsive">
                {for themes}
            </div>
        </div>
    }
}
