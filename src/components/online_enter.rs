use wasm_bindgen_futures::spawn_local;
use web_sys::{HtmlElement, HtmlInputElement};
use yew::prelude::*;

use crate::{
    components::ui::{avatar, icon, Icon},
    link::{read_code, CODE_LENGTH},
    online::{self, Problem},
    storage::{load_online_name, save_online_name},
};

fn explain(problem: Problem) -> &'static str {
    match problem {
        Problem::NoRoom => "Não achamos essa sala. Confira o código.",
        Problem::Full => "Essa sala já está cheia.",
        Problem::Removed => "O dono da sala tirou você.",
        Problem::Elsewhere => "Essa sala está aberta em outra aba.",
        Problem::OldVersion => "O jogo foi atualizado. Recarregue a página para entrar.",
        Problem::TooManyTries => "Muitas tentativas. Espere um minuto e tente de novo.",
        Problem::NoSignal => "Sem conexão. Confira a internet e tente de novo.",
        Problem::NameTaken => "Já tem alguém com esse nome na sala. Use outro.",
        Problem::TooFewPlayers => "Falta gente para começar.",
        Problem::Other => "Algo deu errado. Tente de novo.",
    }
}

#[derive(Properties, PartialEq)]
pub struct Props {
    pub code: String,
    pub problem: Option<Problem>,
    /// The code and the name.
    pub on_enter: Callback<(String, String)>,
    pub on_leave: Callback<()>,
}

#[function_component(OnlineEnter)]
pub fn online_enter(props: &Props) -> Html {
    let code = use_state(|| props.code.clone());
    let name = use_state(load_online_name);
    let message = use_state(|| props.problem.map(explain));
    let creating = use_state(|| false);
    let name_field = use_node_ref();
    let code_field = use_node_ref();

    let focus = |field: &NodeRef| {
        if let Some(field) = field.cast::<HtmlElement>() {
            let _ = field.focus();
        }
    };
    // `None`, and says so, without one.
    let named = {
        let (name, message, name_field) = (name.clone(), message.clone(), name_field.clone());
        move || {
            let name = name.trim().to_string();
            if name.is_empty() {
                message.set(Some("Escreva seu nome primeiro."));
                focus(&name_field);
                return None;
            }
            save_online_name(&name);
            Some(name)
        }
    };

    let on_join = {
        let (code, message, code_field) = (code.clone(), message.clone(), code_field.clone());
        let (named, on_enter) = (named.clone(), props.on_enter.clone());
        move |e: SubmitEvent| {
            e.prevent_default();
            let Some(name) = named() else { return };
            if code.len() < CODE_LENGTH {
                message.set(Some("O código tem 4 letras ou números."));
                focus(&code_field);
                return;
            }
            on_enter.emit(((*code).clone(), name));
        }
    };
    let on_create = {
        let (message, creating) = (message.clone(), creating.clone());
        let on_enter = props.on_enter.clone();
        move |_| {
            let Some(name) = named() else { return };
            let (message, creating) = (message.clone(), creating.clone());
            let on_enter = on_enter.clone();
            message.set(None);
            creating.set(true);
            spawn_local(async move {
                match online::new_room().await {
                    Ok(code) => on_enter.emit((code, name)),
                    Err(problem) => {
                        message.set(Some(explain(problem)));
                        creating.set(false);
                    }
                }
            });
        }
    };

    let typed = |state: &UseStateHandle<String>, read: fn(&str) -> String| {
        let state = state.clone();
        move |e: InputEvent| {
            let field = e.target_unchecked_into::<HtmlInputElement>();
            let text = read(&field.value());
            field.set_value(&text); // also when the state stays the same
            state.set(text);
        }
    };

    html! {
        <main class="online">
            <header class="online-header">
                <button
                    type="button"
                    class="btn"
                    aria-label="Voltar"
                    onclick={props.on_leave.reform(|_| ())}
                >
                    {icon(Icon::Back)}<span class="only-wide">{"Voltar"}</span>
                </button>
                <h1>{"Jogar online"}</h1>
            </header>

            <form class="panel enter" onsubmit={on_join}>
                <div class="enter-name">
                    {avatar(name.trim(), 0)}
                    <label>
                        {"Seu nome"}
                        <input
                            ref={name_field}
                            class="field"
                            type="text"
                            maxlength="12"
                            autocomplete="nickname"
                            value={(*name).clone()}
                            oninput={typed(&name, str::to_string)}
                        />
                    </label>
                </div>
                if let Some(message) = *message {
                    <p class="enter-message" role="alert">{message}</p>
                }
                <section class="enter-join">
                    <h2>{"Entrar numa sala"}</h2>
                    <label class="code">
                        {"Código da sala"}
                        // One field, drawn as four boxes.
                        <span class="code-field">
                            <input
                                ref={code_field}
                                type="text"
                                autocomplete="off"
                                autocapitalize="characters"
                                spellcheck="false"
                                value={(*code).clone()}
                                oninput={typed(&code, read_code)}
                            />
                            {code_boxes(&code)}
                        </span>
                    </label>
                    <button type="submit" class="btn btn-main">{"Entrar"}</button>
                </section>
                <section>
                    <h2>{"Criar uma sala"}</h2>
                    <p>{"Você escolhe o tema e a pontuação, e chama até 3 amigos por link ou código."}</p>
                    <button type="button" class="btn" disabled={*creating} onclick={on_create}>
                        {icon(Icon::Plus)}{if *creating { "Criando…" } else { "Criar sala" }}
                    </button>
                </section>
            </form>
        </main>
    }
}

pub fn code_boxes(code: &str) -> Html {
    let letters = code.chars().map(Some).chain(std::iter::repeat(None));

    html! {
        <span class="code-boxes" aria-hidden="true">
            {for letters.take(CODE_LENGTH).map(|letter| html! {
                <span>{for letter}</span>
            })}
        </span>
    }
}
