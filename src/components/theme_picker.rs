use js_sys::JsString;
use web_sys::HtmlInputElement;
use yew::prelude::*;

use crate::{
    components::ui::{icon, Dialog, Icon, ThemeButton},
    theme::{Theme, THEMES},
};

#[derive(Properties, PartialEq)]
pub struct Props {
    pub selected: &'static Theme,
    pub on_pick: Callback<&'static Theme>,
    pub on_close: Callback<()>,
}

/// Lowercase, without accents: "numeros" finds "Números".
fn plain(text: &str) -> String {
    String::from(JsString::from(text).normalize("NFD"))
        .chars()
        .filter(|c| !('\u{300}'..='\u{36f}').contains(c))
        .flat_map(char::to_lowercase)
        .collect()
}

#[function_component(ThemePicker)]
pub fn theme_picker(props: &Props) -> Html {
    let search = use_state(String::new);
    let wanted = plain(search.trim());
    let found: Vec<_> = THEMES
        .iter()
        .filter(|theme| plain(theme.name).contains(&wanted))
        .collect();

    let oninput = {
        let search = search.clone();
        move |e: InputEvent| search.set(e.target_unchecked_into::<HtmlInputElement>().value())
    };

    html! {
        <Dialog label="Todos os temas" class="page" on_close={props.on_close.clone()}>
            <header class="picker-header">
                // Focus starts here: on a phone, the search would open the keyboard.
                <h2 class="title" tabindex="-1" autofocus=true>{"Todos os temas"}</h2>
                <label class="field picker-search">
                    {icon(Icon::Search)}
                    <input
                        type="search"
                        aria-label="Buscar temas"
                        placeholder={format!("Buscar entre {} temas", THEMES.len())}
                        {oninput}
                    />
                </label>
                <button
                    type="button"
                    class="btn btn-icon"
                    aria-label="Fechar"
                    onclick={props.on_close.reform(|_| ())}
                >
                    {icon(Icon::Close)}
                </button>
            </header>
            <p class={if found.is_empty() { "picker-empty" } else { "sr-only" }} role="status">
                {match found.len() {
                    0 => "Nenhum tema com esse nome.".to_string(),
                    1 => "1 tema".to_string(),
                    n => format!("{n} temas"),
                }}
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
