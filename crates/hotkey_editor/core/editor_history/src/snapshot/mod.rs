use alloc::string::String;
use core::fmt;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

pub(crate) const FIELD_SEPARATOR: char = '\u{1F}';

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct EditorSnapshot {
    keys_text: String,
    layout_text: String,
}

impl Layer for EditorSnapshot {
    type Layer = DomainLayer;
}

impl ValueObject for EditorSnapshot {}

impl EditorSnapshot {
    pub fn keys_text(&self) -> &str {
        &self.keys_text
    }

    pub fn layout_text(&self) -> &str {
        &self.layout_text
    }
}

impl From<(String, String)> for EditorSnapshot {
    fn from((keys_text, layout_text): (String, String)) -> Self {
        Self {
            keys_text,
            layout_text,
        }
    }
}

impl From<(&str, &str)> for EditorSnapshot {
    fn from((keys_text, layout_text): (&str, &str)) -> Self {
        Self::from((String::from(keys_text), String::from(layout_text)))
    }
}

impl fmt::Display for EditorSnapshot {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self {
            keys_text,
            layout_text,
        } = self;
        write!(formatter, "{keys_text}{FIELD_SEPARATOR}{layout_text}")
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use alloc::format;
    use alloc::string::ToString;

    pub(crate) mod fixture {
        use super::*;

        pub(crate) fn snapshot_factory(name: &str) -> EditorSnapshot {
            let keys_text = format!("keys-{name}");
            let layout_text = format!("grid-{name}");
            EditorSnapshot::from((keys_text, layout_text))
        }
    }

    #[test]
    fn a_snapshot_contains_the_keys_and_the_layout() {
        let snapshot = fixture::snapshot_factory("1");

        let text = snapshot.to_string();

        assert_eq!(snapshot.keys_text(), "keys-1");
        assert_eq!(snapshot.layout_text(), "grid-1");
        assert_eq!(text, "keys-1\u{1F}grid-1");
    }
}
