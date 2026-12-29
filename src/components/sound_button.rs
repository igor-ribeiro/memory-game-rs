use yew::prelude::*;

use crate::{
    components::ui::{icon, Icon},
    effects::{set_sound, sound_on},
    text::use_text,
};

#[derive(Properties, PartialEq)]
pub struct Props {
    #[prop_or_default]
    pub class: &'static str,
    #[prop_or_default]
    pub icon_only: bool,
}

/// The switch itself is in `effects.js`: read again on every render.
#[function_component(SoundButton)]
pub fn sound_button(props: &Props) -> Html {
    let t = use_text();
    let update = use_force_update();
    let on = sound_on();

    let image = icon(if on { Icon::SoundOn } else { Icon::SoundOff });
    let onclick = move |_| {
        set_sound(!sound_on());
        update.force_update();
    };

    html! {
        <button
            type="button"
            class={classes!("btn", "sound-button", props.icon_only.then_some("btn-icon"), props.class)}
            aria-label={props.icon_only.then_some(t.sound)}
            aria-pressed={props.icon_only.then(|| on.to_string())}
            data-silent=""
            {onclick}
        >
            {image}
            if !props.icon_only {
                <span>{if on { t.sound_on } else { t.sound_off }}</span>
            }
        </button>
    }
}
