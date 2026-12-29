use crate::components::app::components::shell::components::resolve_page::presentation::UnresolvedView;
use crate::services::carriers::InspectedAbility;
use hotkey_editor_application::identity::ObjectIdentity;

pub(super) struct FightColumnPresentation {
    pub(super) name: String,
    pub(super) object_identity: ObjectIdentity,
    pub(super) icon_address: Option<String>,
    pub(super) carrier_count: usize,
    pub(super) lock_state: bool,
    pub(super) inspection: InspectedAbility,
}

impl From<&UnresolvedView> for FightColumnPresentation {
    fn from(unresolved_view: &UnresolvedView) -> Self {
        let ability = unresolved_view.ability();
        let name = ability.name().to_owned();
        let object_identity = ability.object_identity();
        let icon_address = ability.icon_address().map(str::to_owned);
        let carrier_count = unresolved_view.carrier_count();
        let carrier_unit_identities_reference = unresolved_view.carrier_unit_identities();
        let carrier_unit_identities = carrier_unit_identities_reference.to_vec();
        let lock_state = carrier_unit_identities.is_empty();
        let inspection_name = name.clone();
        let inspection = InspectedAbility::from((inspection_name, carrier_unit_identities));
        Self {
            name,
            object_identity,
            icon_address,
            carrier_count,
            lock_state,
            inspection,
        }
    }
}
