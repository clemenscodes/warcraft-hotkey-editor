use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct BodyTextView {
    pub text: String,
}

impl Layer for BodyTextView {
    type Layer = PresentationLayer;
}

impl View for BodyTextView {}
