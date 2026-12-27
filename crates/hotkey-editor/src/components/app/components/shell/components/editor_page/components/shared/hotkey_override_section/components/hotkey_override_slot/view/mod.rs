use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;
use std::rc::Rc;
use warcraft_keybinds::{GridSlotId, InspectorDetail};

#[derive(Clone, PartialEq)]
pub struct HotkeyOverrideSlotView {
    pub detail: Option<InspectorDetail>,
    pub active_container_slots: Rc<[GridSlotId]>,
}

impl Layer for HotkeyOverrideSlotView {
    type Layer = PresentationLayer;
}

impl View for HotkeyOverrideSlotView {}
