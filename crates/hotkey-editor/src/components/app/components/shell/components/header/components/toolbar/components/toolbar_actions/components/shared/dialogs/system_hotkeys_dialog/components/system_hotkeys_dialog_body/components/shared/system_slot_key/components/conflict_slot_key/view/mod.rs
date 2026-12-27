use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct ConflictSlotKeyView {
    pub label: String,
}

impl Layer for ConflictSlotKeyView {
    type Layer = PresentationLayer;
}

impl View for ConflictSlotKeyView {}
