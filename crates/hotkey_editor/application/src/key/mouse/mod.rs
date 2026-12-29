use crate::key::error::KeyCodeError;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub enum MouseButton {
    BackButton,
    ForwardButton,
}

impl Layer for MouseButton {
    type Layer = ApplicationLayer;
}

impl TryFrom<u32> for MouseButton {
    type Error = KeyCodeError;

    fn try_from(code: u32) -> Result<Self, Self::Error> {
        match code {
            5 => Ok(Self::BackButton),
            6 => Ok(Self::ForwardButton),
            _ => Err(KeyCodeError::from(code)),
        }
    }
}

impl From<MouseButton> for u32 {
    fn from(mouse_button: MouseButton) -> Self {
        match mouse_button {
            MouseButton::BackButton => 5,
            MouseButton::ForwardButton => 6,
        }
    }
}

impl fmt::Display for MouseButton {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BackButton => formatter.write_str("Mouse4"),
            Self::ForwardButton => formatter.write_str("Mouse5"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::string::ToString;

    #[test]
    fn a_button_has_a_code_and_a_label() {
        let codes = [5, 6];

        let mouse_buttons = codes.map(|code| MouseButton::try_from(code).unwrap());

        let outputs = mouse_buttons.map(|mouse_button| mouse_button.to_string());
        assert_eq!(outputs, ["Mouse4", "Mouse5"]);
        assert_eq!(mouse_buttons.map(u32::from), codes);
    }

    #[test]
    fn a_code_of_no_button_is_an_error() {
        let code = 4;

        let error = MouseButton::try_from(code).unwrap_err();

        assert_eq!(error, KeyCodeError::from(code));
    }
}
