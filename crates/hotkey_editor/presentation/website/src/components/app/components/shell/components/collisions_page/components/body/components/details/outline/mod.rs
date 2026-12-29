use super::clash_marker::ClashMarker;
use super::pair_row::AbilityPair;
use hotkey_editor_application::identity::ObjectIdentity;

#[derive(Clone, PartialEq)]
pub(crate) struct ConflictAbilityData {
    pub(crate) name: String,
    pub(crate) ability_identity: ObjectIdentity,
    pub(crate) icon_address: Option<String>,
    pub(crate) unit_identity: ObjectIdentity,
}

#[derive(Clone, PartialEq)]
pub(crate) struct ConflictCardModel {
    pub(crate) role_label: String,
    pub(crate) pair: Option<AbilityPair>,
    pub(crate) multiple_conflicts: Vec<ConflictAbilityData>,
    pub(crate) marker: ClashMarker,
}

struct ClashLayout {
    pair: Option<AbilityPair>,
    multiple_conflicts: Vec<ConflictAbilityData>,
}

impl From<(String, ClashMarker, Vec<ConflictAbilityData>)> for ConflictCardModel {
    fn from(
        (role_label, marker, abilities): (String, ClashMarker, Vec<ConflictAbilityData>),
    ) -> Self {
        let clash = if abilities.len() == 2 {
            let mut ability_entries = abilities.into_iter();
            let left_side = ability_entries.next().expect("checked len == 2");
            let right = ability_entries.next().expect("checked len == 2");
            let pair_marker = marker.clone();
            let ability_pair = AbilityPair::from((left_side, right, pair_marker));
            ClashLayout {
                pair: Some(ability_pair),
                multiple_conflicts: Vec::new(),
            }
        } else {
            ClashLayout {
                pair: None,
                multiple_conflicts: abilities,
            }
        };
        Self {
            role_label,
            pair: clash.pair,
            multiple_conflicts: clash.multiple_conflicts,
            marker,
        }
    }
}
