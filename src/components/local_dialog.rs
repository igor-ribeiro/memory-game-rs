use web_sys::HtmlInputElement;
use yew::prelude::*;

use crate::{components::ui::Dialog, online::Problem, text::use_text};

#[derive(Properties, PartialEq)]
pub struct Props {
    /// Names already in the room.
    pub taken: Vec<String>,
    pub on_add: Callback<String>,
    pub on_close: Callback<()>,
}

/// Online: someone else on this device.
#[function_component(LocalDialog)]
pub fn local_dialog(props: &Props) -> Html {
    let t = use_text();
    let field = use_node_ref();
    let problem = use_state(|| None);

    let onsubmit = {
        let (field, problem) = (field.clone(), problem.clone());
        let (taken, on_add) = (props.taken.clone(), props.on_add.clone());
        move |e: SubmitEvent| {
            e.prevent_default();
            let Some(field) = field.cast::<HtmlInputElement>() else {
                return;
            };
            let name = field.value().trim().to_string();
            if name.is_empty() {
                problem.set(Some(t.no_name_local));
            } else if taken.contains(&name) {
                problem.set(Some((t.problem)(Problem::NameTaken)));
            } else {
                on_add.emit(name);
                return;
            }
            let _ = field.focus();
        }
    };

    html! {
        <Dialog label={t.add_player} on_close={props.on_close.clone()}>
            <form class="stack" {onsubmit}>
                <div>
                    <h2 class="title">{t.add_player}</h2>
                    <p>{t.add_player_hint}</p>
                </div>
                <input
                    ref={field}
                    class="field"
                    type="text"
                    maxlength="12"
                    autocomplete="off"
                    autofocus=true
                    aria-label={t.local_name}
                    placeholder={t.local_name}
                />
                if let Some(problem) = *problem {
                    <p class="enter-message" role="alert">{problem}</p>
                }
                <div class="choices choices-row">
                    <button type="submit" class="btn btn-main">{t.add}</button>
                    <button type="button" class="btn" onclick={props.on_close.reform(|_| ())}>{t.back}</button>
                </div>
            </form>
        </Dialog>
    }
}
