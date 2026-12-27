use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct MaxHeadingView {
    pub text: &'static str,
}

impl Layer for MaxHeadingView {
    type Layer = PresentationLayer;
}

impl View for MaxHeadingView {}
