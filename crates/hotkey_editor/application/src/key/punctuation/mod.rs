use crate::key::error::KeyCodeError;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub enum Punctuation {
    Semicolon,
    EqualSign,
    Comma,
    MinusSign,
    Period,
    Slash,
    Backtick,
    LeftBracket,
    Backslash,
    RightBracket,
    Quote,
}

impl Layer for Punctuation {
    type Layer = ApplicationLayer;
}

impl TryFrom<u32> for Punctuation {
    type Error = KeyCodeError;

    fn try_from(code: u32) -> Result<Self, Self::Error> {
        match code {
            186 => Ok(Self::Semicolon),
            187 => Ok(Self::EqualSign),
            188 => Ok(Self::Comma),
            189 => Ok(Self::MinusSign),
            190 => Ok(Self::Period),
            191 => Ok(Self::Slash),
            192 => Ok(Self::Backtick),
            219 => Ok(Self::LeftBracket),
            220 => Ok(Self::Backslash),
            221 => Ok(Self::RightBracket),
            222 => Ok(Self::Quote),
            _ => Err(KeyCodeError::from(code)),
        }
    }
}

impl From<Punctuation> for u32 {
    fn from(punctuation: Punctuation) -> Self {
        match punctuation {
            Punctuation::Semicolon => 186,
            Punctuation::EqualSign => 187,
            Punctuation::Comma => 188,
            Punctuation::MinusSign => 189,
            Punctuation::Period => 190,
            Punctuation::Slash => 191,
            Punctuation::Backtick => 192,
            Punctuation::LeftBracket => 219,
            Punctuation::Backslash => 220,
            Punctuation::RightBracket => 221,
            Punctuation::Quote => 222,
        }
    }
}

impl fmt::Display for Punctuation {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Semicolon => formatter.write_str(";"),
            Self::EqualSign => formatter.write_str("="),
            Self::Comma => formatter.write_str(","),
            Self::MinusSign => formatter.write_str("-"),
            Self::Period => formatter.write_str("."),
            Self::Slash => formatter.write_str("/"),
            Self::Backtick => formatter.write_str("`"),
            Self::LeftBracket => formatter.write_str("["),
            Self::Backslash => formatter.write_str(r"\"),
            Self::RightBracket => formatter.write_str("]"),
            Self::Quote => formatter.write_str("'"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::string::ToString;

    #[test]
    fn a_punctuation_key_has_a_code_and_a_label() {
        let codes = [186, 187, 188, 189, 190, 191, 192, 219, 220, 221, 222];

        let punctuations = codes.map(|code| Punctuation::try_from(code).unwrap());

        let outputs = punctuations.map(|punctuation| punctuation.to_string());
        let expectation = [";", "=", ",", "-", ".", "/", "`", "[", r"\", "]", "'"];
        assert_eq!(outputs, expectation);
        assert_eq!(punctuations.map(u32::from), codes);
    }

    #[test]
    fn a_code_of_no_punctuation_is_an_error() {
        let codes = [185, 193, 223];

        let errors = codes.map(|code| Punctuation::try_from(code).unwrap_err());

        assert_eq!(errors, codes.map(KeyCodeError::from));
    }
}
