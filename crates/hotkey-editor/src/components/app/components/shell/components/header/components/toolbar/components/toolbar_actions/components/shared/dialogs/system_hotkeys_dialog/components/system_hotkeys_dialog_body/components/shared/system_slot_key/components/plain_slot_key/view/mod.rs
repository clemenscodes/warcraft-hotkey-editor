use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct PlainSlotKeyView {
    pub label: String,
}

impl Layer for PlainSlotKeyView {
    type Layer = PresentationLayer;
}

impl View for PlainSlotKeyView {}
