use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use std::fmt;
use std::string::String;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct RaceError {
    text: String,
}

impl Layer for RaceError {
    type Layer = ApplicationLayer;
}

impl From<&str> for RaceError {
    fn from(text: &str) -> Self {
        let text = String::from(text);
        Self { text }
    }
}

impl fmt::Display for RaceError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "`{}` names no race", self.text)
    }
}

impl std::error::Error for RaceError {}

#[cfg(test)]
mod tests {
    use super::*;
    use std::string::ToString;

    #[test]
    fn the_error_names_its_text() {
        let error = RaceError::from("Naga");

        let text = error.to_string();

        assert_eq!(text, "`Naga` names no race");
    }
}
