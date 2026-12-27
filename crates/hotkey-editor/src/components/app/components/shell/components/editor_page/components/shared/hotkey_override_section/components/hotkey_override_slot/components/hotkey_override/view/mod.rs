use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;
use std::rc::Rc;
use warcraft_keybinds::GridSlotId;
use warcraft_keybinds::InspectorDetail;

#[derive(Clone, PartialEq)]
pub struct HotkeyOverrideView {
    pub detail: InspectorDetail,
    pub active_container_slots: Rc<[GridSlotId]>,
}

impl Layer for HotkeyOverrideView {
    type Layer = PresentationLayer;
}

impl View for HotkeyOverrideView {}
