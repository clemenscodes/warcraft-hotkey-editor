use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct ModeSelectionError {
    text: String,
}

impl Layer for ModeSelectionError {
    type Layer = ApplicationLayer;
}

impl From<&str> for ModeSelectionError {
    fn from(text: &str) -> Self {
        let text = String::from(text);
        Self { text }
    }
}

impl fmt::Display for ModeSelectionError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "`{}` names no mode of the game", self.text)
    }
}

impl core::error::Error for ModeSelectionError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_text_without_a_mode_is_an_error_that_names_the_text() {
        let error = ModeSelectionError::from("ladder");

        let text = error.to_string();

        assert_eq!(text, "`ladder` names no mode of the game");
    }
}
