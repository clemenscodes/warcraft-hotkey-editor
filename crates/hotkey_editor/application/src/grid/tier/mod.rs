use crate::identity::ObjectIdentity;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct TierSelection {
    tier_indexes: BTreeMap<ObjectIdentity, usize>,
}

impl Layer for TierSelection {
    type Layer = ApplicationLayer;
}

impl TierSelection {
    pub fn resolve_tier_index(&self, object_identity: ObjectIdentity) -> usize {
        let tier_index = self.tier_indexes.get(&object_identity);
        tier_index.copied().unwrap_or_default()
    }

    pub fn resolve_tier_indexes(&self) -> impl Iterator<Item = (ObjectIdentity, usize)> {
        let tier_indexes = self.tier_indexes.iter();
        tier_indexes.map(|(object_identity, tier_index)| (*object_identity, *tier_index))
    }

    pub fn set_tier_index(self, object_identity: ObjectIdentity, tier_index: usize) -> Self {
        let Self { mut tier_indexes } = self;
        tier_indexes.insert(object_identity, tier_index);
        Self { tier_indexes }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_object_has_its_selected_tier_and_every_other_one_the_first() {
        let object_identity = ObjectIdentity::from("Rhme");

        let tier_selection = TierSelection::default().set_tier_index(object_identity, 2);

        assert_eq!(tier_selection.resolve_tier_index(object_identity), 2);
        assert_eq!(
            tier_selection.resolve_tier_index(ObjectIdentity::from("Rhar")),
            0
        );
        let tier_indexes = tier_selection.resolve_tier_indexes();
        assert_eq!(Vec::from_iter(tier_indexes), [(object_identity, 2)]);
    }
}
