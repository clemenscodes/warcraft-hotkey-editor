use core::fmt;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub enum GridLayoutError {
    LetterCount { letter_count: usize },
    Character { character: char },
}

impl Layer for GridLayoutError {
    type Layer = DomainLayer;
}

impl ValueObject for GridLayoutError {}

impl From<usize> for GridLayoutError {
    fn from(letter_count: usize) -> Self {
        Self::LetterCount { letter_count }
    }
}

impl From<char> for GridLayoutError {
    fn from(character: char) -> Self {
        Self::Character { character }
    }
}

impl fmt::Display for GridLayoutError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::LetterCount { letter_count } => write!(
                formatter,
                "a layout has a letter for each of its twelve cells and not {letter_count}"
            ),
            Self::Character { character } => write!(formatter, "`{character}` is no letter"),
        }
    }
}

impl core::error::Error for GridLayoutError {}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::string::ToString;

    #[test]
    fn every_error_names_what_is_wrong() {
        let errors = [GridLayoutError::from(3), GridLayoutError::from('1')];

        let texts = errors.map(|error| error.to_string());

        let expectation = [
            "a layout has a letter for each of its twelve cells and not 3",
            "`1` is no letter",
        ];
        assert_eq!(texts, expectation);
    }
}
