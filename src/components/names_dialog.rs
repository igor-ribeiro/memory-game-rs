use rules::local::MAX_PLAYERS;
use web_sys::HtmlInputElement;
use yew::prelude::*;

use crate::components::ui::{avatar, icon, Dialog, Icon};

pub fn default_name(player: usize) -> String {
    format!("Jogador {}", player + 1)
}

#[derive(Properties, PartialEq)]
pub struct Props {
    pub names: Vec<String>,
    pub on_start: Callback<Vec<String>>,
    pub on_close: Callback<()>,
}

#[function_component(NamesDialog)]
pub fn names_dialog(props: &Props) -> Html {
    let names = use_state(|| props.names.clone());

    let edit = |change: Box<dyn Fn(&mut Vec<String>)>| {
        let names = names.clone();
        move || {
            let mut next = (*names).clone();
            change(&mut next);
            names.set(next);
        }
    };

    let players = names.iter().enumerate().map(|(i, name)| {
        let oninput = {
            let names = names.clone();
            move |e: InputEvent| {
                let mut next = (*names).clone();
                next[i] = e.target_unchecked_into::<HtmlInputElement>().value();
                names.set(next);
            }
        };
        let remove = edit(Box::new(move |names| {
            names.remove(i);
        }));
        let shown = if name.trim().is_empty() {
            default_name(i)
        } else {
            name.clone()
        };

        html! {
            <div class="names-player">
                {avatar(shown.trim(), i)}
                <input
                    class="field"
                    type="text"
                    maxlength="12"
                    autocomplete="off"
                    aria-label={format!("Nome do jogador {}", i + 1)}
                    placeholder={default_name(i)}
                    value={name.clone()}
                    {oninput}
                />
                if names.len() > 2 {
                    <button
                        type="button"
                        class="btn btn-icon"
                        aria-label={format!("Remover {}", shown.trim())}
                        onclick={move |_| remove()}
                    >
                        {icon(Icon::Close)}
                    </button>
                }
            </div>
        }
    });

    let add = edit(Box::new(|names| names.push(String::new())));

    let onsubmit = {
        let names = names.clone();
        let on_start = props.on_start.clone();
        move |e: SubmitEvent| {
            e.prevent_default();
            on_start.emit(names.iter().map(|name| name.trim().to_string()).collect());
        }
    };

    html! {
        <Dialog label="Quem vai jogar?" on_close={props.on_close.clone()}>
            <form class="stack" {onsubmit}>
                <div>
                    <h2 class="title">{"Quem vai jogar?"}</h2>
                    <p>{format!("De 2 a {MAX_PLAYERS} pessoas, neste aparelho. O primeiro da lista começa.")}</p>
                </div>
                <div class="names">
                    {for players}
                    if names.len() < MAX_PLAYERS {
                        <button type="button" class="btn" onclick={move |_| add()}>
                            {icon(Icon::Plus)}{"Adicionar jogador"}
                        </button>
                    }
                </div>
                <div class="choices choices-row">
                    // Focus starts here: on a phone, a field would open the keyboard.
                    <button type="submit" class="btn btn-main" autofocus=true>{"Começar"}</button>
                    <button type="button" class="btn" onclick={props.on_close.reform(|_| ())}>{"Voltar"}</button>
                </div>
            </form>
        </Dialog>
    }
}
