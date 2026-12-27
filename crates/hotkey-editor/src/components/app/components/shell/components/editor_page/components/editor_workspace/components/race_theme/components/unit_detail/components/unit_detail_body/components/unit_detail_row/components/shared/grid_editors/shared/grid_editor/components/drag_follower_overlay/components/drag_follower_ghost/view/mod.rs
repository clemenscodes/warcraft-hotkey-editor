use super::presentation::FollowerPresentation;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct DragFollowerGhostView {
    pub presentation: Option<FollowerPresentation>,
}

impl Layer for DragFollowerGhostView {
    type Layer = PresentationLayer;
}

impl View for DragFollowerGhostView {}
