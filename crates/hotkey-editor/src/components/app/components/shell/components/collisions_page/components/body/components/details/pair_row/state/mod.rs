use super::super::clash_marker::ClashMarker;
use super::super::conflict_card_model::ConflictAbilityData;

#[derive(Clone, PartialEq)]
pub struct AbilityPair {
    pub(super) left: ConflictAbilityData,
    pub(super) right: ConflictAbilityData,
    pub(super) marker: ClashMarker,
}

impl From<(ConflictAbilityData, ConflictAbilityData, ClashMarker)> for AbilityPair {
    fn from(
        (left, right, marker): (ConflictAbilityData, ConflictAbilityData, ClashMarker),
    ) -> Self {
        Self {
            left,
            right,
            marker,
        }
    }
}
