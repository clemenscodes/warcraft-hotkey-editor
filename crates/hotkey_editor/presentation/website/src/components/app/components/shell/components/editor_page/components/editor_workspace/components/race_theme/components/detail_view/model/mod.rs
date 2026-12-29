use super::presentation::{ResolvedUnit, UnitCommandGridSlots};
use super::state::DetailViewModel;
use hotkey_editor_application::custom_keys::query::override_target::OverrideTarget;
use hotkey_editor_application::identity::ObjectIdentity;
use hotkey_editor_application::slot::SlotIdentity;
use std::sync::Arc;

pub(super) struct UnitDetailInputs {
    pub(super) unit_identity: ObjectIdentity,
    pub(super) resolved_unit: ResolvedUnit,
    pub(super) command_card_slots: Arc<[SlotIdentity]>,
    pub(super) build_menu_slots: Option<Arc<[SlotIdentity]>>,
    pub(super) uprooted_menu_slots: Option<Arc<[SlotIdentity]>>,
    pub(super) research_menu_slots: Option<Arc<[SlotIdentity]>>,
    pub(super) override_target: OverrideTarget,
}

impl From<UnitDetailInputs> for DetailViewModel {
    fn from(inputs: UnitDetailInputs) -> Self {
        let UnitDetailInputs {
            unit_identity,
            resolved_unit,
            command_card_slots,
            build_menu_slots,
            uprooted_menu_slots,
            research_menu_slots,
            override_target,
        } = inputs;
        let ResolvedUnit {
            unit_name,
            portrait_address,
            has_hero_attributes,
        } = resolved_unit;
        let grid_slots = UnitCommandGridSlots {
            unit_identity,
            command_card_slots,
            build_menu_slots,
            uprooted_menu_slots,
            research_menu_slots,
        };
        Self {
            unit_name,
            unit_identity,
            portrait_address,
            has_hero_attributes,
            grid_slots,
            override_target,
        }
    }
}
