use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct UnitModeError {
    text: String,
}

impl Layer for UnitModeError {
    type Layer = ApplicationLayer;
}

impl From<&str> for UnitModeError {
    fn from(text: &str) -> Self {
        let text = String::from(text);
        Self { text }
    }
}

impl fmt::Display for UnitModeError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "`{}` names no mode of the game", self.text)
    }
}

impl core::error::Error for UnitModeError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_error_names_its_text() {
        let error = UnitModeError::from("arena");

        let text = error.to_string();

        assert_eq!(text, "`arena` names no mode of the game");
    }
}
