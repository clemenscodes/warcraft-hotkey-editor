use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use std::cmp::Ordering;
use std::fmt;
use std::hash::{Hash, Hasher};

const HASH_TERMINATOR: u8 = 0xFF;

#[derive(Clone, Debug, Copy, Default)]
pub struct ObjectIdentity {
    text: &'static str,
}

impl Layer for ObjectIdentity {
    type Layer = ApplicationLayer;
}

impl ObjectIdentity {
    pub const fn new(text: &'static str) -> Self {
        Self { text }
    }

    pub fn text(&self) -> &'static str {
        self.text
    }

    pub fn compare_text(&self, text: &str) -> Ordering {
        let lowercase_bytes = self.text.bytes().map(|byte| byte.to_ascii_lowercase());
        let counterpart_bytes = text.bytes().map(|byte| byte.to_ascii_lowercase());
        lowercase_bytes.cmp(counterpart_bytes)
    }
}

impl From<&'static str> for ObjectIdentity {
    fn from(text: &'static str) -> Self {
        Self::new(text)
    }
}

impl PartialEq for ObjectIdentity {
    fn eq(&self, counterpart: &Self) -> bool {
        self.text.eq_ignore_ascii_case(counterpart.text)
    }
}

impl Eq for ObjectIdentity {}

impl Hash for ObjectIdentity {
    fn hash<HashState: Hasher>(&self, hash_state: &mut HashState) {
        for byte in self.text.bytes() {
            hash_state.write_u8(byte.to_ascii_lowercase());
        }
        hash_state.write_u8(HASH_TERMINATOR);
    }
}

impl PartialOrd for ObjectIdentity {
    fn partial_cmp(&self, counterpart: &Self) -> Option<Ordering> {
        Some(self.cmp(counterpart))
    }
}

impl Ord for ObjectIdentity {
    fn cmp(&self, counterpart: &Self) -> Ordering {
        self.compare_text(counterpart.text)
    }
}

impl fmt::Display for ObjectIdentity {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.text)
    }
}

#[cfg(test)]
mod tests {
    extern crate std;

    use super::*;
    use std::collections::HashSet;
    use std::string::String;
    use std::string::ToString;

    #[test]
    fn an_identity_contains_and_reads_as_its_text() {
        let text = "hpea";

        let identity = ObjectIdentity::from(text);

        assert_eq!(identity.text(), "hpea");
        assert_eq!(identity.to_string(), "hpea");
    }

    #[test]
    fn identities_are_in_the_order_of_their_texts() {
        let identity = ObjectIdentity::new("Aaaa");
        let counterpart = ObjectIdentity::new("Zzzz");

        assert_eq!(identity.partial_cmp(&counterpart), Some(Ordering::Less));
    }

    #[test]
    fn the_order_of_identities_ignores_the_case_of_ascii() {
        let identity = ObjectIdentity::new("acad");
        let counterpart = ObjectIdentity::new("ACAE");

        assert_eq!(identity.cmp(&counterpart), Ordering::Less);
    }

    #[test]
    fn a_text_in_any_case_finds_its_identity_in_a_list_in_order() {
        let identities = ["acvs", "AHbz", "hpea"].map(ObjectIdentity::new);
        let texts = ["ACvs", "ahbz", "HPEA", "hpe", "zzzz"].map(String::from);

        let positions = texts
            .map(|text| identities.binary_search_by(|identity| identity.compare_text(&text)));

        assert_eq!(positions, [Ok(0), Ok(1), Ok(2), Err(2), Err(3)]);
    }

    #[test]
    fn the_equality_of_identities_ignores_the_case_of_ascii() {
        let identity = ObjectIdentity::new("ACvs");

        let counterpart = ObjectIdentity::new("acvs");

        assert_eq!(identity, counterpart);
    }

    #[test]
    fn the_hash_of_an_identity_ignores_the_case_of_ascii() {
        let identity = ObjectIdentity::new("ACvs");
        let counterpart = ObjectIdentity::new("acvs");

        let identities = HashSet::from([identity]);

        assert!(identities.contains(&counterpart));
    }
}
