use super::state::EditableKeycapState;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct EditableKeycapView {
    pub label: String,
    pub state: EditableKeycapState,
}

impl Layer for EditableKeycapView {
    type Layer = PresentationLayer;
}

impl View for EditableKeycapView {}
