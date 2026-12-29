use rules::local::Action;
use web_sys::HtmlImageElement;
use yew::prelude::*;

use crate::components::game_provider::GameContext;

#[function_component(Board)]
pub fn board() -> Html {
    let game = use_context::<GameContext>().unwrap();
    let theme = game.theme;
    let (cols, rows) = theme.board_grid();

    use_effect_with_deps(
        |theme| {
            // Preload the sprite.
            let image = HtmlImageElement::new().unwrap();
            image.set_src(theme.sprite);
        },
        theme,
    );

    let cards = game.cards().enumerate().map(|(position, card)| {
        let number = position + 1;
        let label = if card.found {
            format!("Carta {number}, figura {}, par encontrado", card.value + 1)
        } else if card.flipped {
            format!("Carta {number}, figura {}", card.value + 1)
        } else {
            format!("Carta {number}, virada para baixo")
        };
        let onclick = {
            let game = game.clone();
            move |_| game.dispatch(Action::FlipCard(position))
        };

        html! {
            <button
                key={format!("{}-{position}", game.shuffles)}
                type="button"
                class="card"
                style={format!("--position: {position}")}
                aria-label={label}
                data-flipped={card.flipped.to_string()}
                data-found={card.found.to_string()}
                {onclick}
            >
                <span class="card-front" aria-hidden="true">
                    <span class="face" style={theme.face_style(card.value as i32)}></span>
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
                data-done={game.board_done.to_string()}
            >
                {for cards}
            </div>
        </div>
    }
}
