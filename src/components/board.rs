use web_sys::HtmlImageElement;
use yew::prelude::*;

use crate::theme::Theme;

#[derive(Clone, PartialEq)]
pub struct CardFace {
    /// `None`: this device does not know it yet.
    pub value: Option<usize>,
    pub flipped: bool,
    pub found: bool,
}

#[derive(Properties, PartialEq)]
pub struct Props {
    pub theme: &'static Theme,
    pub cards: Vec<CardFace>,
    pub done: bool,
    /// Another number deals the cards again.
    #[prop_or_default]
    pub deal: u32,
    pub on_flip: Callback<usize>,
}

#[function_component(Board)]
pub fn board(props: &Props) -> Html {
    let theme = props.theme;
    let (cols, rows) = theme.board_grid();
    // Online, a card that turns back loses its value at once: it still shows while turning.
    let shown = use_mut_ref(Vec::new);

    use_effect_with_deps(
        |theme| {
            // Preload the sprite.
            let image = HtmlImageElement::new().unwrap();
            image.set_src(theme.sprite);
        },
        theme,
    );

    let mut shown = shown.borrow_mut();
    shown.resize(props.cards.len(), 0);

    let cards = props.cards.iter().enumerate().map(|(position, card)| {
        let value = card.value.unwrap_or(shown[position]);
        shown[position] = value;
        let number = position + 1;
        let label = if card.found {
            format!("Carta {number}, figura {}, par encontrado", value + 1)
        } else if card.flipped {
            format!("Carta {number}, figura {}", value + 1)
        } else {
            format!("Carta {number}, virada para baixo")
        };
        let onclick = props.on_flip.reform(move |_: MouseEvent| position);

        html! {
            <button
                key={format!("{}-{position}", props.deal)}
                type="button"
                class="card"
                style={format!("--position: {position}")}
                aria-label={label}
                data-flipped={card.flipped.to_string()}
                data-found={card.found.to_string()}
                {onclick}
            >
                <span class="card-front" aria-hidden="true">
                    <span class="face" style={theme.face_style(value as i32)}></span>
                </span>
                <span class="card-back" aria-hidden="true">{number}</span>
            </button>
        }
    });

    // The same grid lies on its side when the space is tall.
    html! {
        <div class="board">
            <div
                class="board-cards"
                style={format!("--long: {cols}; --short: {rows}")}
                data-done={props.done.to_string()}
            >
                {for cards}
            </div>
        </div>
    }
}
