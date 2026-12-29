use yew::prelude::*;

use crate::text::{Lang, Language};

#[derive(Properties, PartialEq)]
pub struct Props {
    #[prop_or_default]
    pub class: &'static str,
}

/// Both languages, side by side. Each is named in itself.
#[function_component(LanguageSwitch)]
pub fn language_switch(props: &Props) -> Html {
    let Language { lang, set } = use_context::<Language>().unwrap();

    let option = |to: Lang, short: &str, name: &str| {
        html! {
            <button
                type="button"
                lang={to.text().tag}
                aria-label={format!("{short}, {name}")}
                aria-pressed={(to == lang).to_string()}
                onclick={set.reform(move |_| to)}
            >
                {short}
            </button>
        }
    };

    html! {
        <div class={classes!("segments", "language", props.class)} role="group" aria-label={lang.text().language}>
            {option(Lang::Pt, "PT", "Português")}
            {option(Lang::En, "EN", "English")}
        </div>
    }
}
