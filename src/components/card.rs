use yew::prelude::*;

use super::game_provider::GameContext;

#[derive(Properties, PartialEq, Clone)]
pub struct Props {
    pub card: rules::local::Card,
    pub on_flip: Callback<usize>,
    pub position: usize,
    pub style: String,
    pub front_style: String,
}

#[function_component(Card)]
pub fn card(props: &Props) -> Html {
    let Props {
        card,
        on_flip,
        position,
        front_style,
        style,
        ..
    } = props.clone();

    let game = use_context::<GameContext>().unwrap();
    let on_click = move |_| on_flip.emit(position);

    html! {
        <div
            role="button"
            style={style}
            class={classes!(
                "card".to_string(),
                game.started.then_some("").or(Some("opacity-0 animate-start")),
                card.found
                    .then_some("is-correct")
                    .or(Some("cursor-pointer")),
            )}
            onclick={on_click}
            data-flipped={card.flipped.to_string()}
        >
                <span
                    class="card-front"
                    style={front_style}
                ></span>
                <span class="card-back">
                    {position + 1}
                </span>
        </div>
    }
}
