use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct CollisionsPageView {
    pub kind: Option<String>,
    pub entry: Option<String>,
}

impl Layer for CollisionsPageView {
    type Layer = PresentationLayer;
}

impl View for CollisionsPageView {}
