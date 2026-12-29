pub mod error;

use crate::key::error::KeyCodeError;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use error::LetterError;
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct Letter {
    character: char,
}

impl Layer for Letter {
    type Layer = ApplicationLayer;
}

impl Letter {
    pub fn character(&self) -> char {
        self.character
    }
}

impl TryFrom<char> for Letter {
    type Error = LetterError;

    fn try_from(character: char) -> Result<Self, Self::Error> {
        if character.is_ascii_alphabetic() {
            Ok(Self {
                character: character.to_ascii_uppercase(),
            })
        } else {
            Err(LetterError::from(character))
        }
    }
}

impl TryFrom<u32> for Letter {
    type Error = KeyCodeError;

    fn try_from(code: u32) -> Result<Self, Self::Error> {
        ('A'..='Z')
            .find(|character| u32::from(*character) == code)
            .map(|character| Self { character })
            .ok_or(KeyCodeError::from(code))
    }
}

impl From<Letter> for u32 {
    fn from(letter: Letter) -> Self {
        Self::from(letter.character)
    }
}

impl fmt::Display for Letter {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.character)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::string::String;
    use std::string::ToString;
    use std::vec::Vec;

    #[test]
    fn every_code_from_65_to_90_is_a_letter() {
        let codes = Vec::from_iter(65..=90);

        let letters = Vec::from_iter(codes.iter().map(|code| Letter::try_from(*code).unwrap()));

        let output = String::from_iter(letters.iter().map(Letter::character));
        assert_eq!(output, "ABCDEFGHIJKLMNOPQRSTUVWXYZ");
        assert_eq!(Vec::from_iter(letters.into_iter().map(u32::from)), codes);
    }

    #[test]
    fn a_letter_is_in_upper_case() {
        let characters = ['q', 'Q'];

        let letters = characters.map(|character| Letter::try_from(character).unwrap());

        assert_eq!(letters.map(|letter| letter.to_string()), ["Q", "Q"]);
    }

    #[test]
    fn a_character_or_a_code_of_no_letter_is_an_error() {
        let character = '1';
        let code = 64;

        let letter_error = Letter::try_from(character).unwrap_err();
        let key_code_error = Letter::try_from(code).unwrap_err();

        assert_eq!(letter_error, LetterError::from(character));
        assert_eq!(key_code_error, KeyCodeError::from(code));
    }
}
