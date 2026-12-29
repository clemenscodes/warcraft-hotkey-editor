use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct LetterError {
    character: char,
}

impl Layer for LetterError {
    type Layer = ApplicationLayer;
}

impl LetterError {
    pub fn character(&self) -> char {
        self.character
    }
}

impl From<char> for LetterError {
    fn from(character: char) -> Self {
        Self { character }
    }
}

impl fmt::Display for LetterError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "the character {:?} is no letter from A to Z",
            self.character
        )
    }
}

impl std::error::Error for LetterError {}

#[cfg(test)]
mod tests {
    use super::*;
    use std::string::ToString;

    #[test]
    fn an_error_names_the_character() {
        let error = LetterError::from('1');

        let output = error.to_string();

        assert_eq!(error.character(), '1');
        assert_eq!(output, "the character '1' is no letter from A to Z");
    }
}
