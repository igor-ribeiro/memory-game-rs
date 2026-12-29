use web_sys::HtmlDialogElement;
use yew::prelude::*;

use crate::theme::Theme;

const PLAYER_COLORS: [&str; 4] = ["#ffd60a", "#ff8fab", "#7cc6ff", "#ffa552"];

pub enum Icon {
    Back,
    Clock,
    Close,
    Crown,
    Eye,
    Group,
    Home,
    Menu,
    Next,
    One,
    Plus,
    Redo,
    Search,
    Star,
}

pub fn icon(icon: Icon) -> Html {
    let shape = match icon {
        Icon::Back => r#"<path d="M15 5 8 12l7 7"/>"#,
        Icon::Clock => r#"<circle cx="12" cy="13" r="8"/><path d="M12 8v5l3 2M9 2h6"/>"#,
        Icon::Close => r#"<path d="M6 6l12 12M18 6 6 18"/>"#,
        Icon::Crown => r#"<path d="M4 18h16M4.5 14.5 3 6.5l5 4 4-6.5 4 6.5 5-4-1.5 8Z"/>"#,
        Icon::Eye => {
            r#"<path d="M2 12c4-7 16-7 20 0-4 7-16 7-20 0Z"/><circle cx="12" cy="12" r="3"/>"#
        }
        Icon::Group => {
            r#"<circle cx="8" cy="8" r="3.5"/><path d="M1.5 20c0-4 2.5-6 6.5-6s6.5 2 6.5 6"/><path d="M15 4.8a3.5 3.5 0 0 1 0 6.4M18 14.5c3 .8 4.5 2.5 4.5 5.5"/>"#
        }
        Icon::Home => r#"<path d="M4 11 12 4l8 7v9h-5v-6H9v6H4Z"/>"#,
        Icon::Menu => r#"<path d="M5 12h.01M12 12h.01M19 12h.01" stroke-width="4"/>"#,
        Icon::Next => r#"<path d="M5 12h14M13 6l6 6-6 6"/>"#,
        Icon::One => r#"<circle cx="12" cy="8" r="4"/><path d="M4 21c0-5 3-7 8-7s8 2 8 7"/>"#,
        Icon::Plus => r#"<path d="M12 5v14M5 12h14"/>"#,
        Icon::Redo => r#"<path d="M20 11a8 8 0 1 0-2 6M20 4v7h-7"/>"#,
        Icon::Search => r#"<circle cx="11" cy="11" r="7"/><path d="m16 16 5 5"/>"#,
        Icon::Star => {
            r#"<path d="m12 3 2.8 5.8 6.2.9-4.5 4.4 1 6.3-5.5-3-5.5 3 1-6.3L3 9.7l6.200-.9Z"/>"#
        }
    };

    Html::from_html_unchecked(
        format!(
            r#"<svg class="icon" aria-hidden="true" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.6" stroke-linecap="round" stroke-linejoin="round">{shape}</svg>"#
        )
        .into(),
    )
}

pub fn avatar(name: &str, player: usize) -> Html {
    let initial: String = name.chars().take(1).flat_map(char::to_uppercase).collect();
    let style = format!("background: {}", PLAYER_COLORS[player]);

    html! { <span class="avatar" {style} aria-hidden="true">{initial}</span> }
}

/// `count` faces of the theme, spread over its sprite.
pub fn faces(theme: &Theme, count: i32) -> Html {
    (0..count.min(theme.pairs))
        .map(|i| {
            let style = theme.face_style(i * theme.pairs / count.min(theme.pairs));
            html! { <span class="face" {style}></span> }
        })
        .collect()
}

pub fn count(n: i64, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}

/// `75` is "1:15".
pub fn clock(seconds: i64) -> String {
    format!("{}:{:02}", seconds / 60, seconds % 60)
}

#[derive(Properties, PartialEq)]
pub struct ThemeButtonProps {
    pub theme: &'static Theme,
    #[prop_or_default]
    pub selected: Option<bool>,
    #[prop_or(1)]
    pub faces: i32,
    pub on_pick: Callback<&'static Theme>,
}

#[function_component(ThemeButton)]
pub fn theme_button(props: &ThemeButtonProps) -> Html {
    let theme = props.theme;

    html! {
        <button
            type="button"
            class="theme-button"
            aria-pressed={props.selected.map(|selected| selected.to_string())}
            onclick={props.on_pick.reform(move |_| theme)}
        >
            <span class="theme-button-faces" aria-hidden="true">{faces(theme, props.faces)}</span>
            <span class="theme-button-name">{theme.name}</span>
            <span class="theme-button-pairs">{count(theme.pairs as i64, "par", "pares")}</span>
        </button>
    }
}

#[derive(Properties, PartialEq)]
pub struct DialogProps {
    pub label: AttrValue,
    /// Also called for the Esc key.
    pub on_close: Callback<()>,
    #[prop_or("sheet")]
    pub class: &'static str,
    pub children: Children,
}

/// Open for as long as it is rendered. The browser keeps the focus inside.
#[function_component(Dialog)]
pub fn dialog(props: &DialogProps) -> Html {
    let dialog = use_node_ref();

    use_effect_with_deps(
        |dialog| {
            if let Some(dialog) = dialog.cast::<HtmlDialogElement>() {
                let _ = dialog.show_modal();
            }
        },
        dialog.clone(),
    );

    html! {
        <dialog
            ref={dialog}
            class={props.class}
            aria-label={props.label.clone()}
            onclose={props.on_close.reform(|_| ())}
        >
            {for props.children.iter()}
        </dialog>
    }
}
