use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct CollisionKindTabCountView {
    pub count: usize,
}

impl Layer for CollisionKindTabCountView {
    type Layer = PresentationLayer;
}

impl View for CollisionKindTabCountView {}
