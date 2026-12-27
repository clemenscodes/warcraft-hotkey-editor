use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct IdleKeycapView {
    pub label: String,
}

impl Layer for IdleKeycapView {
    type Layer = PresentationLayer;
}

impl View for IdleKeycapView {}
