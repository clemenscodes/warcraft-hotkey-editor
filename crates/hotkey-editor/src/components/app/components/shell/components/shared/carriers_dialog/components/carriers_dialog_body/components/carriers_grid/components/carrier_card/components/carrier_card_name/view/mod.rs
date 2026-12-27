use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct CarrierCardNameView {
    pub text: String,
}

impl Layer for CarrierCardNameView {
    type Layer = PresentationLayer;
}

impl View for CarrierCardNameView {}
