use crate::key::error::KeyCodeError;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use std::fmt;

const CODE_START: u32 = 111;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct FunctionKey {
    ordinal: u32,
}

impl Layer for FunctionKey {
    type Layer = ApplicationLayer;
}

impl FunctionKey {
    pub fn ordinal(&self) -> u32 {
        self.ordinal
    }
}

impl TryFrom<u32> for FunctionKey {
    type Error = KeyCodeError;

    fn try_from(code: u32) -> Result<Self, Self::Error> {
        (1..=12)
            .find(|ordinal| CODE_START + ordinal == code)
            .map(|ordinal| Self { ordinal })
            .ok_or(KeyCodeError::from(code))
    }
}

impl From<FunctionKey> for u32 {
    fn from(function_key: FunctionKey) -> Self {
        CODE_START + function_key.ordinal
    }
}

impl fmt::Display for FunctionKey {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "F{}", self.ordinal)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::string::ToString;

    #[test]
    fn every_code_from_112_to_123_is_a_function_key() {
        let codes = [112, 113, 114, 115, 116, 117, 118, 119, 120, 121, 122, 123];

        let function_keys = codes.map(|code| FunctionKey::try_from(code).unwrap());

        let expectation = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12];
        assert_eq!(
            function_keys.map(|function_key| function_key.ordinal()),
            expectation
        );
        assert_eq!(function_keys.map(u32::from), codes);
        assert_eq!(function_keys[11].to_string(), "F12");
    }

    #[test]
    fn a_code_of_no_function_key_is_an_error() {
        let codes = [111, 124];

        let errors = codes.map(|code| FunctionKey::try_from(code).unwrap_err());

        assert_eq!(errors, codes.map(KeyCodeError::from));
    }
}
