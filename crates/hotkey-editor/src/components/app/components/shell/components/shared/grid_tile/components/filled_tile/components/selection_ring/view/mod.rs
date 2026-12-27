use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct SelectionRingView {
    pub selected: bool,
}

impl Layer for SelectionRingView {
    type Layer = PresentationLayer;
}

impl View for SelectionRingView {}
