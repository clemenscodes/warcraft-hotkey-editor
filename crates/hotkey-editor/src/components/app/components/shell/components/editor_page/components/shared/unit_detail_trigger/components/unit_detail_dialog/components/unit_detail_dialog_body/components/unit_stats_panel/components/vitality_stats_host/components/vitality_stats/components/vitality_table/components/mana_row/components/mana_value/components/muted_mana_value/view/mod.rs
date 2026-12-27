use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct MutedManaValueView {
    pub text: String,
}

impl Layer for MutedManaValueView {
    type Layer = PresentationLayer;
}

impl View for MutedManaValueView {}
