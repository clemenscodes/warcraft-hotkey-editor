mod error;

use crate::key::KeyCode;
use crate::key::letter::Letter;
use crate::key::mouse::MouseButton;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
pub use error::HotkeyTokenError;
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub enum HotkeyToken {
    Letter { letter: Letter },
    EscapeKey,
    MouseButton { mouse_button: MouseButton },
}

impl Layer for HotkeyToken {
    type Layer = ApplicationLayer;
}

impl HotkeyToken {
    pub fn maybe_letter(&self) -> Option<Letter> {
        match self {
            Self::Letter { letter } => Some(*letter),
            Self::EscapeKey | Self::MouseButton { .. } => None,
        }
    }
}

impl From<Letter> for HotkeyToken {
    fn from(letter: Letter) -> Self {
        Self::Letter { letter }
    }
}

impl From<MouseButton> for HotkeyToken {
    fn from(mouse_button: MouseButton) -> Self {
        Self::MouseButton { mouse_button }
    }
}

impl From<HotkeyToken> for KeyCode {
    fn from(token: HotkeyToken) -> Self {
        match token {
            HotkeyToken::Letter { letter } => Self::from(letter),
            HotkeyToken::EscapeKey => Self::EscapeKey,
            HotkeyToken::MouseButton { mouse_button } => Self::from(mouse_button),
        }
    }
}

impl TryFrom<KeyCode> for HotkeyToken {
    type Error = HotkeyTokenError;

    fn try_from(key_code: KeyCode) -> Result<Self, Self::Error> {
        match key_code {
            KeyCode::Letter { letter } => Ok(Self::from(letter)),
            KeyCode::EscapeKey => Ok(Self::EscapeKey),
            KeyCode::MouseButton { mouse_button } => Ok(Self::from(mouse_button)),
            _ => Err(HotkeyTokenError::from(key_code)),
        }
    }
}

impl fmt::Display for HotkeyToken {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let key_code = KeyCode::from(*self);
        write!(formatter, "{key_code}")
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use std::string::ToString;

    pub(crate) mod fixture {
        use crate::hotkey::token::HotkeyToken;
        use crate::key::letter::Letter;
        use crate::key::mouse::MouseButton;

        pub(crate) fn token_factory() -> [HotkeyToken; 4] {
            let letter = Letter::try_from('Q').unwrap();
            [
                HotkeyToken::from(letter),
                HotkeyToken::EscapeKey,
                HotkeyToken::from(MouseButton::ForwardButton),
                HotkeyToken::from(MouseButton::BackButton),
            ]
        }
    }

    #[test]
    fn every_token_is_made_of_its_key_code() {
        let tokens = fixture::token_factory();

        let key_codes = tokens.map(KeyCode::from);

        assert_eq!(key_codes.map(HotkeyToken::try_from), tokens.map(Ok));
    }

    #[test]
    fn a_key_code_of_no_token_is_an_error() {
        let key_code = KeyCode::SpaceKey;

        let token = HotkeyToken::try_from(key_code);

        assert_eq!(token, Err(HotkeyTokenError::from(key_code)));
    }

    #[test]
    fn every_token_reads_as_the_label_of_its_key() {
        let tokens = fixture::token_factory();

        let texts = tokens.map(|token| token.to_string());

        assert_eq!(texts, ["Q", "Esc", "Mouse5", "Mouse4"]);
    }

    #[test]
    fn only_the_token_of_a_letter_has_a_letter() {
        let tokens = fixture::token_factory();

        let letters = tokens.map(|token| token.maybe_letter());

        let letter = Letter::try_from('Q').unwrap();
        assert_eq!(letters, [Some(letter), None, None, None]);
    }
}
