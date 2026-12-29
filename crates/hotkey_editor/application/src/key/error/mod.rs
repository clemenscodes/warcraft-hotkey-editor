use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct KeyCodeError {
    code: u32,
}

impl Layer for KeyCodeError {
    type Layer = ApplicationLayer;
}

impl KeyCodeError {
    pub fn code(&self) -> u32 {
        self.code
    }
}

impl From<u32> for KeyCodeError {
    fn from(code: u32) -> Self {
        Self { code }
    }
}

impl fmt::Display for KeyCodeError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "the code {} is no key Warcraft III accepts",
            self.code
        )
    }
}

impl std::error::Error for KeyCodeError {}

#[cfg(test)]
mod tests {
    use super::*;
    use std::string::ToString;

    #[test]
    fn an_error_names_the_code() {
        let error = KeyCodeError::from(999);

        let output = error.to_string();

        assert_eq!(error.code(), 999);
        assert_eq!(output, "the code 999 is no key Warcraft III accepts");
    }
}
