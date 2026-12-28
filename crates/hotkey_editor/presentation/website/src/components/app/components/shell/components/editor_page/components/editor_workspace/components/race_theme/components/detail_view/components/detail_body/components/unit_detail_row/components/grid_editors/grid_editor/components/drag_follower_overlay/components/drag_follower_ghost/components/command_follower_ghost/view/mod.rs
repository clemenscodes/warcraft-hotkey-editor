use super::super::super::presentation::FollowerPresentation;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct CommandFollowerGhostView {
    pub presentation: FollowerPresentation,
}

impl Layer for CommandFollowerGhostView {
    type Layer = PresentationLayer;
}

impl View for CommandFollowerGhostView {}
