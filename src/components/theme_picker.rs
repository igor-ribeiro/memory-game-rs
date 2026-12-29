use web_sys::HtmlInputElement;
use yew::prelude::*;

use crate::{
    components::ui::{icon, Dialog, Icon, ThemeButton},
    text::use_text,
    theme::{plain, themes, Theme, THEMES},
};

#[derive(Properties, PartialEq)]
pub struct Props {
    pub selected: &'static Theme,
    pub on_pick: Callback<&'static Theme>,
    pub on_close: Callback<()>,
}

#[function_component(ThemePicker)]
pub fn theme_picker(props: &Props) -> Html {
    let t = use_text();
    let search = use_state(String::new);
    let wanted = plain(search.trim());
    let found: Vec<_> = themes(t.lang)
        .into_iter()
        .filter(|theme| plain(theme.name(t.lang)).contains(&wanted))
        .collect();

    let oninput = {
        let search = search.clone();
        move |e: InputEvent| search.set(e.target_unchecked_into::<HtmlInputElement>().value())
    };

    html! {
        <Dialog label={t.all_themes} class="page" on_close={props.on_close.clone()}>
            <header class="picker-header">
                // Focus starts here: on a phone, the search would open the keyboard.
                <h2 class="title" tabindex="-1" autofocus=true>{t.all_themes}</h2>
                <label class="field picker-search">
                    {icon(Icon::Search)}
                    <input
                        type="search"
                        aria-label={t.search_themes}
                        placeholder={(t.search_n_themes)(THEMES.len())}
                        {oninput}
                    />
                </label>
                <button
                    type="button"
                    class="btn btn-icon"
                    aria-label={t.close}
                    onclick={props.on_close.reform(|_| ())}
                >
                    {icon(Icon::Close)}
                </button>
            </header>
            <p class={if found.is_empty() { "picker-empty" } else { "sr-only" }} role="status">
                {(t.themes_found)(found.len())}
            </p>
            <div class="picker-themes">
                {for found.into_iter().map(|theme| html! {
                    <ThemeButton
                        key={theme.id}
                        {theme}
                        faces={4}
                        selected={Some(theme == props.selected)}
                        on_pick={props.on_pick.clone()}
                    />
                })}
            </div>
        </Dialog>
    }
}
