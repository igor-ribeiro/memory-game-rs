use rules::Mode;
use yew::prelude::*;

use crate::{
    app::{Setup, Who},
    components::{
        language_switch::LanguageSwitch,
        new_version::NewVersion,
        sound_button::SoundButton,
        ui::{faces, icon, Icon, ThemeButton},
    },
    online,
    text::use_text,
    theme::{themes, Theme, THEMES},
};

#[derive(Properties, PartialEq)]
pub struct Props {
    pub setup: Setup,
    pub on_change: Callback<Setup>,
    pub on_themes: Callback<()>,
    pub on_play: Callback<()>,
}

#[function_component(Lobby)]
pub fn lobby(props: &Props) -> Html {
    let Props {
        setup,
        on_change,
        on_themes,
        on_play,
    } = props;
    let t = use_text();
    let theme = setup.theme;

    let option = |label: &str, image: Icon, selected: bool, next: Setup| {
        html! {
            <button
                type="button"
                aria-pressed={selected.to_string()}
                onclick={on_change.reform(move |_| next.clone())}
            >
                {icon(image)}{label}
            </button>
        }
    };
    let who = |who| Setup {
        who,
        ..setup.clone()
    };
    let mode = |mode| Setup {
        mode,
        ..setup.clone()
    };

    let on_pick = {
        let setup = setup.clone();
        on_change.reform(move |theme: &'static Theme| Setup {
            theme,
            ..setup.clone()
        })
    };

    let play = |class: &'static str| {
        html! {
            <button type="button" class={classes!("btn", "btn-main", class)} onclick={on_play.reform(|_| ())}>
                {t.play}
            </button>
        }
    };

    html! {
        <>
        <NewVersion />
        <main class="lobby">
            <header class="lobby-header">
                <span class="logo" aria-hidden="true">{faces(&THEMES[0], 2)}</span>
                <h1>{t.title}</h1>
                <LanguageSwitch />
                <SoundButton icon_only=true />
            </header>

            <div class="lobby-hero">
                <div class="fan" aria-hidden="true">{faces(theme, 5)}</div>
                <section class="lobby-setup">
                    <div class="lobby-theme">
                        <h2>{theme.name(t.lang)}</h2>
                        <span class="tag">{(t.pairs)(theme.pairs as i64)}</span>
                    </div>
                    <div class="segments" role="group" aria-label={t.who_plays}>
                        {option(t.alone, Icon::One, setup.who == Who::Alone, who(Who::Alone))}
                        {option(t.group, Icon::Group, setup.who == Who::Group, who(Who::Group))}
                        if online::server().is_some() {
                            {option(t.online, Icon::Net, setup.who == Who::Online, who(Who::Online))}
                        }
                    </div>
                    <div class="segments" role="group" aria-label={t.scoring}>
                        {option(t.points, Icon::Star, setup.mode == Mode::Points, mode(Mode::Points))}
                        {option(t.time, Icon::Clock, setup.mode == Mode::Time, mode(Mode::Time))}
                    </div>
                    {play("only-wide")}
                </section>
            </div>

            <section class="lobby-themes">
                <div class="lobby-themes-title">
                    <h2>{t.pick_theme}</h2>
                    <button type="button" class="btn" onclick={on_themes.reform(|_| ())}>
                        {icon(Icon::Search)}{(t.all_n_themes)(THEMES.len())}
                    </button>
                </div>
                <div class="theme-row">
                    {for themes(t.lang).into_iter().map(|item| html! {
                        <ThemeButton
                            key={item.id}
                            theme={item}
                            selected={Some(item == theme)}
                            on_pick={on_pick.clone()}
                        />
                    })}
                </div>
                {play("only-compact")}
            </section>
        </main>
        </>
    }
}
