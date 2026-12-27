use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct FollowerIconView {
    pub src: String,
    pub alt: String,
}

impl Layer for FollowerIconView {
    type Layer = PresentationLayer;
}

impl View for FollowerIconView {}
