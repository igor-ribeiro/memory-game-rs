use js_sys::Function;
use wasm_bindgen::prelude::*;
use yew::prelude::*;

use crate::{link, text::use_text};

#[wasm_bindgen(module = "/src/update.js")]
extern "C" {
    fn watch(found: &Function) -> Function;
}

#[derive(Properties, PartialEq)]
pub struct Props {
    /// The room already said so.
    #[prop_or_default]
    pub known: bool,
    /// The room to go to after the update.
    #[prop_or_default]
    pub code: String,
}

/// A button, only when there is a newer game. Not for a match: it loads the page again.
#[function_component(NewVersion)]
pub fn new_version(props: &Props) -> Html {
    let t = use_text();
    let found = use_state(|| props.known);

    {
        let found = found.setter();
        use_effect_with_deps(
            move |_| {
                let listener = Closure::<dyn Fn()>::new(move || found.set(true));
                let stop = watch(listener.as_ref().unchecked_ref());
                move || {
                    let _ = stop.call0(&JsValue::NULL);
                    drop(listener);
                }
            },
            (),
        );
    }

    let code = props.code.clone();
    let update = move |_| {
        if !code.is_empty() {
            link::set_address(&code);
        }
        link::reload();
    };

    html! {
        <div class="new-version" role="status">
            if *found {
                <span>{t.new_version}</span>
                <button type="button" class="btn btn-yellow" onclick={update}>{t.update}</button>
            }
        </div>
    }
}
