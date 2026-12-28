use super::presentation::{ResolvedUnit, UnitCommandGridSlots};
use super::state::DetailViewModel;
use hotkey_editor_application::custom_keys::query::override_target::OverrideTargetView;
use keybind_core_slot::SlotIdentity;
use std::rc::Rc;
use warcraft_core_identity::ObjectIdentity;

pub(super) struct UnitDetailInputs {
    pub(super) unit_identity: ObjectIdentity,
    pub(super) resolved_unit: ResolvedUnit,
    pub(super) command_card_slots: Rc<[SlotIdentity]>,
    pub(super) build_menu_slots: Option<Rc<[SlotIdentity]>>,
    pub(super) uprooted_menu_slots: Option<Rc<[SlotIdentity]>>,
    pub(super) research_menu_slots: Option<Rc<[SlotIdentity]>>,
    pub(super) override_target: OverrideTargetView,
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
            hero_attributes,
        } = resolved_unit;
        let has_hero_attributes = hero_attributes.is_some();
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
