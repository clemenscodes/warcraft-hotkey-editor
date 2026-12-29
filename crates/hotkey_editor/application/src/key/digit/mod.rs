use crate::key::error::KeyCodeError;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use std::fmt;

const CODE_START: u32 = 48;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct Digit {
    digit: u32,
}

impl Layer for Digit {
    type Layer = ApplicationLayer;
}

impl Digit {
    pub fn digit(&self) -> u32 {
        self.digit
    }
}

impl TryFrom<u32> for Digit {
    type Error = KeyCodeError;

    fn try_from(code: u32) -> Result<Self, Self::Error> {
        (0..=9)
            .find(|digit| CODE_START + digit == code)
            .map(|digit| Self { digit })
            .ok_or(KeyCodeError::from(code))
    }
}

impl From<Digit> for u32 {
    fn from(digit: Digit) -> Self {
        CODE_START + digit.digit
    }
}

impl fmt::Display for Digit {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.digit)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::string::ToString;

    #[test]
    fn every_code_from_48_to_57_is_a_digit() {
        let codes = [48, 49, 50, 51, 52, 53, 54, 55, 56, 57];

        let digits = codes.map(|code| Digit::try_from(code).unwrap());

        let expectation = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9];
        assert_eq!(digits.map(|digit| digit.digit()), expectation);
        assert_eq!(digits.map(u32::from), codes);
        assert_eq!(digits[7].to_string(), "7");
    }

    #[test]
    fn a_code_of_no_digit_is_an_error() {
        let codes = [47, 58];

        let errors = codes.map(|code| Digit::try_from(code).unwrap_err());

        assert_eq!(errors, codes.map(KeyCodeError::from));
    }
}
