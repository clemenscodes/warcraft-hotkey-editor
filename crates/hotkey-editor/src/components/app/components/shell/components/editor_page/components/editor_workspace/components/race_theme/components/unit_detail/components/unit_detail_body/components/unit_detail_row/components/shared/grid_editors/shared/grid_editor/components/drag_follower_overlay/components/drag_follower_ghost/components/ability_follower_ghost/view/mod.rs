use super::super::super::presentation::FollowerPresentation;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct AbilityFollowerGhostView {
    pub presentation: FollowerPresentation,
}

impl Layer for AbilityFollowerGhostView {
    type Layer = PresentationLayer;
}

impl View for AbilityFollowerGhostView {}
