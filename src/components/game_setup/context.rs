use yew::{Callback, Reducible};

use rules::Mode;

use crate::{game::GameMode, theme::Theme};

#[derive(PartialEq, Eq, Clone, Debug, Copy)]
pub struct GameSetupValue {
    pub game_mode: Option<GameMode>,
    pub mode: Option<Mode>,
    pub theme: Option<&'static Theme>,
}

pub enum GameSetupField {
    Mode(GameMode),
    Score(Mode),
    Theme(&'static Theme),
}

pub enum GameSetupAction {
    Reset,
    Set(GameSetupField),
}

impl Reducible for GameSetupValue {
    type Action = GameSetupAction;

    fn reduce(self: std::rc::Rc<Self>, action: Self::Action) -> std::rc::Rc<Self> {
        let mut next = *self.as_ref();

        match action {
            GameSetupAction::Reset => {
                next.mode = None;
                next.game_mode = None;
                next.theme = None;
            }
            GameSetupAction::Set(field) => match field {
                GameSetupField::Score(value) => {
                    next.mode = Some(value);
                }
                GameSetupField::Mode(value) => {
                    next.game_mode = Some(value);
                }
                GameSetupField::Theme(value) => {
                    next.theme = Some(value);
                }
            },
        };

        next.into()
    }
}

#[derive(Clone, PartialEq)]
pub struct GameSetupContext {
    pub setup: GameSetupValue,
    pub reset: Callback<()>,
    pub set: Callback<GameSetupField>,
}
