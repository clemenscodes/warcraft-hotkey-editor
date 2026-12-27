use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct AltStateLabelView {
    pub text: Option<String>,
}

impl Layer for AltStateLabelView {
    type Layer = PresentationLayer;
}

impl View for AltStateLabelView {}
