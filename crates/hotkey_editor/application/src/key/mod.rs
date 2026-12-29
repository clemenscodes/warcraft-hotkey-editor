pub mod digit;
pub mod error;
pub mod function;
pub mod keypad;
pub mod letter;
pub mod mouse;
pub mod punctuation;

use digit::Digit;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use error::KeyCodeError;
use function::FunctionKey;
use keypad::KeypadKey;
use letter::Letter;
use mouse::MouseButton;
use punctuation::Punctuation;
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub enum KeyCode {
    Letter { letter: Letter },
    Digit { digit: Digit },
    FunctionKey { function_key: FunctionKey },
    KeypadKey { keypad_key: KeypadKey },
    Punctuation { punctuation: Punctuation },
    MouseButton { mouse_button: MouseButton },
    BackspaceKey,
    TabKey,
    EnterKey,
    ShiftKey,
    ControlKey,
    AlternateKey,
    PauseKey,
    CapitalLockKey,
    EscapeKey,
    SpaceKey,
    PageUpKey,
    PageDownKey,
    EndKey,
    HomeKey,
    LeftKey,
    UpKey,
    RightKey,
    DownKey,
    InsertKey,
    DeleteKey,
    NumericLockKey,
    ScrollLockKey,
}

impl Layer for KeyCode {
    type Layer = ApplicationLayer;
}

impl KeyCode {
    fn try_parse_control_code(code: u32) -> Result<Self, KeyCodeError> {
        match code {
            8 => Ok(Self::BackspaceKey),
            9 => Ok(Self::TabKey),
            13 => Ok(Self::EnterKey),
            16 => Ok(Self::ShiftKey),
            17 => Ok(Self::ControlKey),
            18 => Ok(Self::AlternateKey),
            19 => Ok(Self::PauseKey),
            20 => Ok(Self::CapitalLockKey),
            27 => Ok(Self::EscapeKey),
            32 => Ok(Self::SpaceKey),
            33 => Ok(Self::PageUpKey),
            34 => Ok(Self::PageDownKey),
            35 => Ok(Self::EndKey),
            36 => Ok(Self::HomeKey),
            37 => Ok(Self::LeftKey),
            38 => Ok(Self::UpKey),
            39 => Ok(Self::RightKey),
            40 => Ok(Self::DownKey),
            45 => Ok(Self::InsertKey),
            46 => Ok(Self::DeleteKey),
            144 => Ok(Self::NumericLockKey),
            145 => Ok(Self::ScrollLockKey),
            _ => Err(KeyCodeError::from(code)),
        }
    }
}

impl From<Letter> for KeyCode {
    fn from(letter: Letter) -> Self {
        Self::Letter { letter }
    }
}

impl From<Digit> for KeyCode {
    fn from(digit: Digit) -> Self {
        Self::Digit { digit }
    }
}

impl From<FunctionKey> for KeyCode {
    fn from(function_key: FunctionKey) -> Self {
        Self::FunctionKey { function_key }
    }
}

impl From<KeypadKey> for KeyCode {
    fn from(keypad_key: KeypadKey) -> Self {
        Self::KeypadKey { keypad_key }
    }
}

impl From<Punctuation> for KeyCode {
    fn from(punctuation: Punctuation) -> Self {
        Self::Punctuation { punctuation }
    }
}

impl From<MouseButton> for KeyCode {
    fn from(mouse_button: MouseButton) -> Self {
        Self::MouseButton { mouse_button }
    }
}

impl TryFrom<u32> for KeyCode {
    type Error = KeyCodeError;

    fn try_from(code: u32) -> Result<Self, Self::Error> {
        let letter = Letter::try_from(code).map(Self::from);
        letter
            .or_else(|error| Digit::try_from(error.code()).map(Self::from))
            .or_else(|error| FunctionKey::try_from(error.code()).map(Self::from))
            .or_else(|error| KeypadKey::try_from(error.code()).map(Self::from))
            .or_else(|error| Punctuation::try_from(error.code()).map(Self::from))
            .or_else(|error| MouseButton::try_from(error.code()).map(Self::from))
            .or_else(|error| Self::try_parse_control_code(error.code()))
    }
}

impl From<KeyCode> for u32 {
    fn from(key_code: KeyCode) -> Self {
        match key_code {
            KeyCode::Letter { letter } => Self::from(letter),
            KeyCode::Digit { digit } => Self::from(digit),
            KeyCode::FunctionKey { function_key } => Self::from(function_key),
            KeyCode::KeypadKey { keypad_key } => Self::from(keypad_key),
            KeyCode::Punctuation { punctuation } => Self::from(punctuation),
            KeyCode::MouseButton { mouse_button } => Self::from(mouse_button),
            KeyCode::BackspaceKey => 8,
            KeyCode::TabKey => 9,
            KeyCode::EnterKey => 13,
            KeyCode::ShiftKey => 16,
            KeyCode::ControlKey => 17,
            KeyCode::AlternateKey => 18,
            KeyCode::PauseKey => 19,
            KeyCode::CapitalLockKey => 20,
            KeyCode::EscapeKey => 27,
            KeyCode::SpaceKey => 32,
            KeyCode::PageUpKey => 33,
            KeyCode::PageDownKey => 34,
            KeyCode::EndKey => 35,
            KeyCode::HomeKey => 36,
            KeyCode::LeftKey => 37,
            KeyCode::UpKey => 38,
            KeyCode::RightKey => 39,
            KeyCode::DownKey => 40,
            KeyCode::InsertKey => 45,
            KeyCode::DeleteKey => 46,
            KeyCode::NumericLockKey => 144,
            KeyCode::ScrollLockKey => 145,
        }
    }
}

impl fmt::Display for KeyCode {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Letter { letter } => write!(formatter, "{letter}"),
            Self::Digit { digit } => write!(formatter, "{digit}"),
            Self::FunctionKey { function_key } => write!(formatter, "{function_key}"),
            Self::KeypadKey { keypad_key } => write!(formatter, "{keypad_key}"),
            Self::Punctuation { punctuation } => write!(formatter, "{punctuation}"),
            Self::MouseButton { mouse_button } => write!(formatter, "{mouse_button}"),
            Self::BackspaceKey => formatter.write_str("Backspace"),
            Self::TabKey => formatter.write_str("Tab"),
            Self::EnterKey => formatter.write_str("Enter"),
            Self::ShiftKey => formatter.write_str("Shift"),
            Self::ControlKey => formatter.write_str("Ctrl"),
            Self::AlternateKey => formatter.write_str("Alt"),
            Self::PauseKey => formatter.write_str("Pause"),
            Self::CapitalLockKey => formatter.write_str("CapsLock"),
            Self::EscapeKey => formatter.write_str("Esc"),
            Self::SpaceKey => formatter.write_str("Space"),
            Self::PageUpKey => formatter.write_str("PageUp"),
            Self::PageDownKey => formatter.write_str("PageDown"),
            Self::EndKey => formatter.write_str("End"),
            Self::HomeKey => formatter.write_str("Home"),
            Self::LeftKey => formatter.write_str("Left"),
            Self::UpKey => formatter.write_str("Up"),
            Self::RightKey => formatter.write_str("Right"),
            Self::DownKey => formatter.write_str("Down"),
            Self::InsertKey => formatter.write_str("Insert"),
            Self::DeleteKey => formatter.write_str("Delete"),
            Self::NumericLockKey => formatter.write_str("NumLock"),
            Self::ScrollLockKey => formatter.write_str("ScrollLock"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::string::ToString;

    #[test]
    fn a_code_of_no_key_is_an_error() {
        let codes = [0, 7, 64, 91, 95, 108, 124, 146, 185, 193, 223, 255, 999];

        let errors = codes.map(|code| KeyCode::try_from(code).unwrap_err());

        let expectation = codes.map(KeyCodeError::from);
        assert_eq!(errors, expectation);
    }

    #[test]
    fn a_key_yields_the_code_it_is_made_from() {
        let codes = [
            5, 6, 8, 9, 13, 16, 17, 18, 19, 20, 27, 32, 33, 34, 35, 36, 37, 38, 39, 40, 45, 46, 48,
            49, 50, 51, 52, 53, 54, 55, 56, 57, 65, 77, 90, 96, 97, 105, 106, 107, 109, 110, 111,
            112, 117, 123, 144, 145, 186, 187, 188, 189, 190, 191, 192, 219, 220, 221, 222,
        ];

        let key_codes = codes.map(|code| KeyCode::try_from(code).unwrap());

        assert_eq!(key_codes.map(u32::from), codes);
    }

    #[test]
    fn a_key_reads_as_its_label() {
        let codes = [
            65, 49, 117, 96, 186, 5, 8, 9, 13, 16, 17, 18, 19, 20, 27, 32, 33, 34, 35, 36, 37, 38,
            39, 40, 45, 46, 144, 145,
        ];

        let outputs = codes.map(|code| KeyCode::try_from(code).unwrap().to_string());

        let expectation = [
            "A",
            "1",
            "F6",
            "Num0",
            ";",
            "Mouse4",
            "Backspace",
            "Tab",
            "Enter",
            "Shift",
            "Ctrl",
            "Alt",
            "Pause",
            "CapsLock",
            "Esc",
            "Space",
            "PageUp",
            "PageDown",
            "End",
            "Home",
            "Left",
            "Up",
            "Right",
            "Down",
            "Insert",
            "Delete",
            "NumLock",
            "ScrollLock",
        ];
        assert_eq!(outputs, expectation);
    }
}
