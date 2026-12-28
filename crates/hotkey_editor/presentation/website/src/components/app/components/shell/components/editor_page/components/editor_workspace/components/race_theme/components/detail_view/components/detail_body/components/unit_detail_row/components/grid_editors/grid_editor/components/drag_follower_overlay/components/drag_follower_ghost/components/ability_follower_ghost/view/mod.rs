use super::super::super::presentation::FollowerPresentation;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct AbilityFollowerGhostView {
    pub presentation: FollowerPresentation,
}

impl Layer for AbilityFollowerGhostView {
    type Layer = PresentationLayer;
}

impl View for AbilityFollowerGhostView {}
