use crate::key::KeyCode;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use std::fmt;
use std::string::String;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum HotkeyTokenError {
    Text { text: String },
    KeyCode { key_code: KeyCode },
}

impl Layer for HotkeyTokenError {
    type Layer = ApplicationLayer;
}

impl From<&str> for HotkeyTokenError {
    fn from(text: &str) -> Self {
        let text = String::from(text);
        Self::Text { text }
    }
}

impl From<KeyCode> for HotkeyTokenError {
    fn from(key_code: KeyCode) -> Self {
        Self::KeyCode { key_code }
    }
}

impl fmt::Display for HotkeyTokenError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Text { text } => write!(formatter, "`{text}` names no token of a hotkey"),
            Self::KeyCode { key_code } => {
                write!(formatter, "the key {key_code} is no token of a hotkey")
            }
        }
    }
}

impl std::error::Error for HotkeyTokenError {}

#[cfg(test)]
mod tests {
    use super::*;
    use std::string::ToString;

    #[test]
    fn the_error_names_the_text_or_the_key() {
        let errors = [
            HotkeyTokenError::from("F5"),
            HotkeyTokenError::from(KeyCode::SpaceKey),
        ];

        let texts = errors.map(|error| error.to_string());

        let expectation = [
            "`F5` names no token of a hotkey",
            "the key Space is no token of a hotkey",
        ];
        assert_eq!(texts, expectation);
    }
}
