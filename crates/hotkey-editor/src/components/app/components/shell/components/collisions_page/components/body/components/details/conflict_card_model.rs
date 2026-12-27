use super::clash_marker::ClashMarker;
use super::pair_row::AbilityPair;
use warcraft_core_identity::ObjectIdentity;

#[derive(Clone, PartialEq)]
pub(crate) struct ConflictAbilityData {
    pub(crate) name: String,
    pub(crate) ability_id: ObjectIdentity,
    pub(crate) icon_url: Option<String>,
    pub(crate) unit_id: ObjectIdentity,
}

#[derive(Clone, PartialEq)]
pub(crate) struct ConflictCardModel {
    pub(crate) role_label: String,
    pub(crate) pair: Option<AbilityPair>,
    pub(crate) multi: Vec<ConflictAbilityData>,
    pub(crate) marker: ClashMarker,
}

struct ClashLayout {
    pair: Option<AbilityPair>,
    multi: Vec<ConflictAbilityData>,
}

impl From<(String, ClashMarker, Vec<ConflictAbilityData>)> for ConflictCardModel {
    fn from(
        (role_label, marker, abilities): (String, ClashMarker, Vec<ConflictAbilityData>),
    ) -> Self {
        let clash = if abilities.len() == 2 {
            let mut ability_iter = abilities.into_iter();
            let left = ability_iter.next().expect("checked len == 2");
            let right = ability_iter.next().expect("checked len == 2");
            let pair_marker = marker.clone();
            let ability_pair = AbilityPair::from((left, right, pair_marker));
            ClashLayout {
                pair: Some(ability_pair),
                multi: Vec::new(),
            }
        } else {
            ClashLayout {
                pair: None,
                multi: abilities,
            }
        };
        Self {
            role_label,
            pair: clash.pair,
            multi: clash.multi,
            marker,
        }
    }
}
