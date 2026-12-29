use super::model::IslandConflictCardModel;
use crate::components::app::components::shell::components::collisions_page::presentation::RivalAbilityView;
use crate::services::carriers::InspectedAbility;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::presentation::Presentation;
use hotkey_editor_application::identity::ObjectIdentity;

#[derive(Clone, PartialEq)]
pub(crate) struct IslandUnitData {
    pub(super) unit_identity: ObjectIdentity,
    pub(super) icon_address: Option<String>,
    pub(super) name: String,
}

#[derive(Clone, PartialEq)]
pub(crate) struct IslandAbilityData {
    pub(super) ability_name: String,
    pub(super) ability_identity: ObjectIdentity,
    pub(super) icon_address: Option<String>,
    pub(super) extra_count: usize,
    pub(super) inspection: InspectedAbility,
}

pub(super) struct IslandConflictCardPresentation {
    pub(super) unit: IslandUnitData,
    pub(super) own_ability: IslandAbilityData,
    pub(super) shared_ability: IslandAbilityData,
}

impl From<&IslandConflictCardModel> for IslandConflictCardPresentation {
    fn from(props: &IslandConflictCardModel) -> Self {
        let conflict = &props.conflict;
        let affected_unit = conflict.unit();
        let unit_identity = affected_unit.unit_identity();
        let icon_address = affected_unit.icon_address().map(str::to_owned);
        let name = affected_unit.name().to_owned();
        let unit = IslandUnitData {
            unit_identity,
            icon_address,
            name,
        };
        let ability = conflict.own_ability();
        let own_ability = Self::compose_ability(ability);
        let partner = conflict.shared_ability();
        let shared_ability = Self::compose_ability(partner);
        Self {
            unit,
            own_ability,
            shared_ability,
        }
    }
}

impl IslandConflictCardPresentation {
    fn compose_ability(view: &RivalAbilityView) -> IslandAbilityData {
        let ability_view = view.ability();
        let ability_name = ability_view.name().to_owned();
        let ability_identity = ability_view.object_identity();
        let icon_address = ability_view.icon_address().map(str::to_owned);
        let extra_count = view.extra_count();
        let carrier_unit_identities = view.carrier_unit_identities().to_vec();
        let inspection = InspectedAbility::from((ability_name.clone(), carrier_unit_identities));
        IslandAbilityData {
            ability_name,
            ability_identity,
            icon_address,
            extra_count,
            inspection,
        }
    }
}

impl Layer for IslandConflictCardPresentation {
    type Layer = PresentationLayer;
}

impl Presentation for IslandConflictCardPresentation {
    type Model = IslandConflictCardModel;
}
