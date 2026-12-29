use super::model::UnitDetailRowModel;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::presentation::Presentation;
use hotkey_editor_application::custom_keys::query::override_target::OverrideTarget;
use hotkey_editor_application::identity::ObjectIdentity;
use hotkey_editor_application::slot::SlotIdentity;
use std::sync::Arc;

pub struct UnitDetailRowPresentation {
    pub(super) unit_identity: ObjectIdentity,
    pub(super) command_card_slots: Arc<[SlotIdentity]>,
    pub(super) build_menu_slots: Option<Arc<[SlotIdentity]>>,
    pub(super) uprooted_menu_slots: Option<Arc<[SlotIdentity]>>,
    pub(super) research_menu_slots: Option<Arc<[SlotIdentity]>>,
    pub(super) override_target: OverrideTarget,
}

impl From<&UnitDetailRowModel> for UnitDetailRowPresentation {
    fn from(model: &UnitDetailRowModel) -> Self {
        let grid_slots = &model.grid_slots;
        let unit_identity = grid_slots.unit_identity;
        let command_card_slots = grid_slots.command_card_slots.clone();
        let build_menu_slots = grid_slots.build_menu_slots.clone();
        let uprooted_menu_slots = grid_slots.uprooted_menu_slots.clone();
        let research_menu_slots = grid_slots.research_menu_slots.clone();
        let override_target = model.override_target.clone();
        Self {
            unit_identity,
            command_card_slots,
            build_menu_slots,
            uprooted_menu_slots,
            research_menu_slots,
            override_target,
        }
    }
}

impl Layer for UnitDetailRowPresentation {
    type Layer = PresentationLayer;
}

impl Presentation for UnitDetailRowPresentation {
    type Model = UnitDetailRowModel;
}
