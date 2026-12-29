use web_sys::HtmlImageElement;
use yew::prelude::*;

use crate::{
    components::ui::{initial, player_color},
    text::use_text,
    theme::Theme,
};

#[derive(Clone, PartialEq)]
pub struct CardFace {
    /// `None`: this device does not know it yet.
    pub value: Option<usize>,
    pub flipped: bool,
    pub found: bool,
}

/// Who found a card.
#[derive(Clone, PartialEq)]
pub struct Finder {
    pub name: String,
    /// Position among the players, for the color.
    pub player: usize,
}

#[derive(Properties, PartialEq)]
pub struct Props {
    pub theme: &'static Theme,
    pub cards: Vec<CardFace>,
    pub done: bool,
    /// Another number deals the cards again.
    #[prop_or_default]
    pub deal: u32,
    /// In the order of `cards`. Empty when only one person plays on this board.
    #[prop_or_default]
    pub finders: Vec<Option<Finder>>,
    /// Whose turn it is, when it goes around: the open cards get their color.
    #[prop_or_default]
    pub player: Option<usize>,
    pub on_flip: Callback<usize>,
}

#[function_component(Board)]
pub fn board(props: &Props) -> Html {
    let t = use_text();
    let theme = props.theme;
    let (cols, rows) = theme.board_grid();
    // Online, a card that turns back loses its value at once: it still shows while turning.
    let shown = use_mut_ref(Vec::new);
    let opener = use_mut_ref(|| props.player);
    let pressed = use_mut_ref(|| None);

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
        let finder = props.finders.get(position).and_then(Option::as_ref);
        let label = if card.found {
            match finder {
                Some(finder) => (t.card_found_by)(number, value + 1, &finder.name),
                None => (t.card_found)(number, value + 1),
            }
        } else if card.flipped {
            (t.card_up)(number, value + 1)
        } else {
            (t.card_down)(number)
        };
        // As the finger lands: a click is lost if it slides, or if the next finger is already down.
        let onpointerdown = {
            let (on_flip, pressed) = (props.on_flip.clone(), pressed.clone());
            move |event: PointerEvent| {
                if event.button() == 0 {
                    *pressed.borrow_mut() = Some(position);
                    on_flip.emit(position);
                }
            }
        };
        // Keyboards and screen readers, which may only click.
        let onclick = {
            let (on_flip, pressed) = (props.on_flip.clone(), pressed.clone());
            move |event: MouseEvent| {
                let was_pressed = pressed.borrow_mut().take() == Some(position);
                if event.detail() == 0 || !was_pressed {
                    on_flip.emit(position);
                }
            }
        };

        html! {
            <button
                key={format!("{}-{position}", props.deal)}
                type="button"
                class="card"
                style={format!("--position: {position}")}
                aria-label={label}
                data-flipped={card.flipped.to_string()}
                data-found={card.found.to_string()}
                {onpointerdown}
                {onclick}
            >
                <span class="card-front" aria-hidden="true">
                    <span class="face" style={theme.face_style(value as i32)}></span>
                </span>
                <span class="card-back" aria-hidden="true">{number}</span>
                if let Some(finder) = finder {
                    <span
                        class="finder"
                        style={format!("background: {}", player_color(finder.player))}
                        aria-hidden="true"
                    >
                        {initial(&finder.name)}
                    </span>
                }
            </button>
        }
    });

    // A wrong pair passes the turn, but it is still theirs until it turns back.
    let open = |card: &&CardFace| card.flipped && !card.found;
    if props.cards.iter().filter(open).count() < 2 {
        *opener.borrow_mut() = props.player;
    }
    let player = opener.borrow().map_or(String::new(), |player| {
        format!("; --player: {}", player_color(player))
    });

    // The same grid lies on its side when the space is tall.
    html! {
        <div class="board">
            <div
                class="board-cards"
                style={format!("--long: {cols}; --short: {rows}{player}")}
                data-done={props.done.to_string()}
            >
                {for cards}
            </div>
        </div>
    }
}
