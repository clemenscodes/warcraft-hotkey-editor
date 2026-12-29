use crate::key::digit::Digit;
use crate::key::error::KeyCodeError;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use std::fmt;

const DIGIT_DISTANCE: u32 = 48;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub enum KeypadKey {
    Digit { digit: Digit },
    MultiplicationSign,
    PlusSign,
    MinusSign,
    DecimalPoint,
    DivisionSign,
}

impl Layer for KeypadKey {
    type Layer = ApplicationLayer;
}

impl TryFrom<u32> for KeypadKey {
    type Error = KeyCodeError;

    fn try_from(code: u32) -> Result<Self, Self::Error> {
        match code {
            96..=105 => {
                let digit_code = code - DIGIT_DISTANCE;
                Digit::try_from(digit_code).map(|digit| Self::Digit { digit })
            }
            106 => Ok(Self::MultiplicationSign),
            107 => Ok(Self::PlusSign),
            109 => Ok(Self::MinusSign),
            110 => Ok(Self::DecimalPoint),
            111 => Ok(Self::DivisionSign),
            _ => Err(KeyCodeError::from(code)),
        }
    }
}

impl From<KeypadKey> for u32 {
    fn from(keypad_key: KeypadKey) -> Self {
        match keypad_key {
            KeypadKey::Digit { digit } => Self::from(digit) + DIGIT_DISTANCE,
            KeypadKey::MultiplicationSign => 106,
            KeypadKey::PlusSign => 107,
            KeypadKey::MinusSign => 109,
            KeypadKey::DecimalPoint => 110,
            KeypadKey::DivisionSign => 111,
        }
    }
}

impl fmt::Display for KeypadKey {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Digit { digit } => write!(formatter, "Num{digit}"),
            Self::MultiplicationSign => formatter.write_str("Num*"),
            Self::PlusSign => formatter.write_str("Num+"),
            Self::MinusSign => formatter.write_str("Num-"),
            Self::DecimalPoint => formatter.write_str("Num."),
            Self::DivisionSign => formatter.write_str("Num/"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::string::ToString;

    #[test]
    fn a_key_of_the_keypad_has_a_code_and_a_label() {
        let codes = [
            96, 97, 98, 99, 100, 101, 102, 103, 104, 105, 106, 107, 109, 110, 111,
        ];

        let keypad_keys = codes.map(|code| KeypadKey::try_from(code).unwrap());

        let expectation = [
            "Num0", "Num1", "Num2", "Num3", "Num4", "Num5", "Num6", "Num7", "Num8", "Num9", "Num*",
            "Num+", "Num-", "Num.", "Num/",
        ];
        assert_eq!(
            keypad_keys.map(|keypad_key| keypad_key.to_string()),
            expectation
        );
        assert_eq!(keypad_keys.map(u32::from), codes);
    }

    #[test]
    fn a_code_of_no_key_of_the_keypad_is_an_error() {
        let codes = [95, 108, 112];

        let errors = codes.map(|code| KeypadKey::try_from(code).unwrap_err());

        assert_eq!(errors, codes.map(KeyCodeError::from));
    }
}
