use rules::Mode;
use yew::prelude::*;

use crate::{
    app::{Setup, Who},
    components::{
        sound_button::SoundButton,
        ui::{count, faces, icon, Icon, ThemeButton},
    },
    online,
    theme::{Theme, THEMES},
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
                {"Jogar"}
            </button>
        }
    };

    html! {
        <main class="lobby">
            <header class="lobby-header">
                <span class="logo" aria-hidden="true">{faces(&THEMES[0], 2)}</span>
                <h1>{"Jogo da memória"}</h1>
                <SoundButton icon_only=true />
            </header>

            <div class="lobby-hero">
                <div class="fan" aria-hidden="true">{faces(theme, 5)}</div>
                <section class="lobby-setup">
                    <div class="lobby-theme">
                        <h2>{theme.name}</h2>
                        <span class="tag">{count(theme.pairs as i64, "par", "pares")}</span>
                    </div>
                    <div class="segments" role="group" aria-label="Quem joga">
                        {option("Sozinho", Icon::One, setup.who == Who::Alone, who(Who::Alone))}
                        {option("Em grupo", Icon::Group, setup.who == Who::Group, who(Who::Group))}
                        if online::server().is_some() {
                            {option("Online", Icon::Net, setup.who == Who::Online, who(Who::Online))}
                        }
                    </div>
                    <div class="segments" role="group" aria-label="Pontuação">
                        {option("Pontos", Icon::Star, setup.mode == Mode::Points, mode(Mode::Points))}
                        {option("Tempo", Icon::Clock, setup.mode == Mode::Time, mode(Mode::Time))}
                    </div>
                    {play("only-wide")}
                </section>
            </div>

            <section class="lobby-themes">
                <div class="lobby-themes-title">
                    <h2>{"Escolha o tema"}</h2>
                    <button type="button" class="btn" onclick={on_themes.reform(|_| ())}>
                        {icon(Icon::Search)}{format!("Todos os {} temas", THEMES.len())}
                    </button>
                </div>
                <div class="theme-row">
                    {for THEMES.iter().map(|item| html! {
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
    }
}
