use crate::components::app::components::shell::components::resolve_page::presentation::MoveView;
use crate::services::carriers::InspectedAbility;
use hotkey_editor_application::identity::ObjectIdentity;

pub(super) struct AnchorColumnPresentation {
    pub(super) name: String,
    pub(super) object_identity: ObjectIdentity,
    pub(super) icon_address: Option<String>,
    pub(super) carrier_count: usize,
    pub(super) winner_state: bool,
    pub(super) lock_state: bool,
    pub(super) inspection: InspectedAbility,
}

impl AnchorColumnPresentation {
    pub(super) fn resolve_move_anchor(move_view: &MoveView) -> Option<Self> {
        let reason = move_view.reason();
        let anchor_ability = reason.partner_ability()?;
        let has_swap = reason.has_swap();
        let winner_state = !has_swap;
        let name = anchor_ability.name().to_owned();
        let object_identity = anchor_ability.object_identity();
        let icon_address = anchor_ability.icon_address().map(str::to_owned);
        let carrier_count = reason.carrier_count().unwrap_or(0);
        let carrier_unit_identities_reference = reason.carrier_unit_identities();
        let carrier_unit_identities = carrier_unit_identities_reference.to_vec();
        let lock_state = carrier_unit_identities.is_empty();
        let inspection_name = name.clone();
        let inspection = InspectedAbility::from((inspection_name, carrier_unit_identities));
        let model = Self {
            name,
            object_identity,
            icon_address,
            carrier_count,
            winner_state,
            lock_state,
            inspection,
        };
        Some(model)
    }
}
