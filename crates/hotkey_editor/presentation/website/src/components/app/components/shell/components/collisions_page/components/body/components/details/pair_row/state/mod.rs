use super::super::clash_marker::ClashMarker;
use super::super::outline::ConflictAbilityData;

#[derive(Clone, PartialEq)]
pub struct AbilityPair {
    pub(super) left_side: ConflictAbilityData,
    pub(super) right: ConflictAbilityData,
    pub(super) marker: ClashMarker,
}

impl From<(ConflictAbilityData, ConflictAbilityData, ClashMarker)> for AbilityPair {
    fn from(
        (left_side, right, marker): (ConflictAbilityData, ConflictAbilityData, ClashMarker),
    ) -> Self {
        Self {
            left_side,
            right,
            marker,
        }
    }
}
