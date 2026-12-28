use super::model::UnitPositionConflictCardModel;
use crate::components::app::components::shell::components::collisions_page::components::body::components::details::outline::{
    ConflictAbilityData, ConflictCardModel,
};
use crate::components::app::components::shell::components::collisions_page::components::body::components::details::clash_marker::ClashMarker;

impl From<&UnitPositionConflictCardModel> for ConflictCardModel {
    fn from(props: &UnitPositionConflictCardModel) -> Self {
        let role_label = props.conflict.role_label().to_owned();
        let coordinate = props.conflict.coordinate();
        let abilities: Vec<ConflictAbilityData> = props
            .conflict
            .abilities()
            .iter()
            .map(|ability| ConflictAbilityData {
                name: ability.name().to_owned(),
                ability_identity: ability.object_identity(),
                icon_address: ability.icon_address().map(str::to_owned),
                unit_identity: props.unit_identity,
            })
            .collect();
        let marker = ClashMarker::Position { coordinate };
        Self::from((role_label, marker, abilities))
    }
}
