use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct TileLabelView {
    pub text: Option<String>,
}

impl Layer for TileLabelView {
    type Layer = PresentationLayer;
}

impl View for TileLabelView {}
