use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct AbilityFillView {
    pub active: bool,
}

impl Layer for AbilityFillView {
    type Layer = PresentationLayer;
}

impl View for AbilityFillView {}
