use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use std::fmt;
use std::sync::Arc;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct KeysText {
    text: Arc<str>,
}

impl Layer for KeysText {
    type Layer = ApplicationLayer;
}

impl From<&str> for KeysText {
    fn from(text: &str) -> Self {
        let text = Arc::from(text);
        Self { text }
    }
}

impl From<String> for KeysText {
    fn from(text: String) -> Self {
        let text = Arc::from(text);
        Self { text }
    }
}

impl KeysText {
    pub fn text(&self) -> &str {
        &self.text
    }
}

impl fmt::Display for KeysText {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_read_as_their_text() {
        let keys_text = KeysText::from("[CmdMove]");

        assert_eq!(keys_text.text(), "[CmdMove]");
        assert_eq!(keys_text.to_string(), keys_text.text());
        assert_eq!(keys_text, KeysText::from(String::from("[CmdMove]")));
    }
}
