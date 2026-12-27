use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct PrimaryAttributeLabelView {
    pub text: String,
}

impl Layer for PrimaryAttributeLabelView {
    type Layer = PresentationLayer;
}

impl View for PrimaryAttributeLabelView {}
