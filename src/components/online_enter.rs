use wasm_bindgen_futures::spawn_local;
use web_sys::{HtmlElement, HtmlInputElement};
use yew::prelude::*;

use crate::{
    components::{
        language_switch::LanguageSwitch,
        new_version::NewVersion,
        ui::{avatar, icon, Icon},
    },
    link::{read_code, CODE_LENGTH},
    online::{self, Problem},
    storage::{load_online_name, save_online_name},
    text::use_text,
};

#[derive(Clone, Copy, PartialEq)]
enum Message {
    NoName,
    ShortCode,
    Problem(Problem),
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
    let t = use_text();
    let code = use_state(|| props.code.clone());
    let name = use_state(load_online_name);
    let message = use_state(|| props.problem.map(Message::Problem));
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
                message.set(Some(Message::NoName));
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
                message.set(Some(Message::ShortCode));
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
                        message.set(Some(Message::Problem(problem)));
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
        <>
            <NewVersion
                known={props.problem == Some(Problem::OldVersion)}
                code={props.code.clone()}
            />
        <main class="online">
            <header class="online-header">
                <button
                    type="button"
                    class="btn"
                    aria-label={t.back}
                    onclick={props.on_leave.reform(|_| ())}
                >
                    {icon(Icon::Back)}<span class="only-wide">{t.back}</span>
                </button>
                <h1>{t.play_online}</h1>
                <LanguageSwitch />
            </header>

            <form class="panel enter" onsubmit={on_join}>
                <div class="enter-name">
                    {avatar(name.trim(), 0)}
                    <label>
                        {t.your_name}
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
                    <p class="enter-message" role="alert">
                        {match message {
                            Message::NoName => t.no_name,
                            Message::ShortCode => t.short_code,
                            Message::Problem(problem) => (t.problem)(problem),
                        }}
                    </p>
                }
                <section class="enter-join">
                    <h2>{t.join_room}</h2>
                    <label class="code">
                        {t.room_code}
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
                    <button type="submit" class="btn btn-main">{t.join}</button>
                </section>
                <section>
                    <h2>{t.new_room}</h2>
                    <p>{t.new_room_hint}</p>
                    <button type="button" class="btn" disabled={*creating} onclick={on_create}>
                        {icon(Icon::Plus)}{if *creating { t.creating } else { t.create_room }}
                    </button>
                </section>
            </form>
        </main>
        </>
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
