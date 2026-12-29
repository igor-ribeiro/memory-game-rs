use crate::{
    components::{
        card::Card,
        game_provider::GameContext,
        game_setup::{context::GameSetupContext, provider::use_game_setup},
    },
    game::Action,
};
use web_sys::HtmlImageElement;
use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct BoardProps {
    // pub children: Children,
}

#[function_component(Board)]
pub fn board() -> Html {
    let GameSetupContext { reset, .. } = use_game_setup();
    let game = use_context::<GameContext>().unwrap();
    let theme = game.theme;
    let board_grid = theme.board_grid();

    use_effect_with_deps(
        |theme| {
            // Preload the sprite.
            let image = HtmlImageElement::new().unwrap();
            image.set_src(theme.sprite);
        },
        theme,
    );

    let board = game.cards.iter().enumerate().map(|(position, card)| {
        let on_flip = {
            let game = game.clone();
            Callback::from(move |pos: usize| game.dispatch(Action::FlipCard(pos)))
        };

        let style = format!(
            "--position: {}; --column: {};",
            position,
            position % board_grid.0 as usize
        );

        html! {
            <Card
                key={card.id.to_string()}
                card={card.clone()}
                {on_flip}
                {position}
                style={style}
                front_style={theme.card_style(card.value)}
            />
        }
    });

    let style = format!(
        "grid-template-columns: repeat({}, var(--card-size));\
            grid-template-rows: repeat({}, var(--card-size));\
            grid-gap: var(--card-gap);",
        board_grid.0, board_grid.1,
    );

    let on_restart_game = {
        let game = game.clone();
        move |_| {
            game.dispatch(Action::RestartGame);
        }
    };

    let on_restart_turn = {
        let game = game.clone();
        move |_| {
            game.dispatch(Action::RestartTurn);
        }
    };

    let on_flash_cards = {
        let game = game.clone();
        move |_| {
            game.dispatch(Action::FlashCards(true));
        }
    };

    let on_reset = { move |_| reset.emit(()) };

    html! {
        <div class="flex-1 flex flex-col gap-3">
            <div class="flex-1 flex items-center justify-center p-2">
                <div
                    class="grid"
                    style={style}
                    data-game-over={game.game_over.to_string()}
                    key={game.game_over.to_string()}
                >
                    {for board}
                </div>
            </div>

            <div class="-cartoon flex gap-2 w-full justify-between  -bg-green-100 rounded">
                <button class="btn bg-green-200" onclick={on_reset}>
                    {"Voltar"}
                </button>

                <div class="flex gap-2">
                    <div class="btn-group">
                        <button class="-btn" onclick={on_restart_game}>
                            {"Recomeçar Jogo"}
                        </button>
                        <button class="-btn" onclick={on_flash_cards} disabled={game.game_started}>
                            {"Mostrar cartas"}
                        </button>
                        <button class="-btn" onclick={on_restart_turn}>
                            {if game.game_over {
                                "Continuar"
                            } else {
                                "Recomeçar"
                            }}
                        </button>
                    </div>
                </div>
            </div>
        </div>
    }
}
