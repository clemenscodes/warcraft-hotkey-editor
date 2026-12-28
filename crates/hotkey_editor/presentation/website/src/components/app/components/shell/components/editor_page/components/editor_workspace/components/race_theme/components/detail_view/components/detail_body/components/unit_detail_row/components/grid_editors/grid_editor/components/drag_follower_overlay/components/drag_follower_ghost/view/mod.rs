use super::presentation::FollowerPresentation;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct DragFollowerGhostView {
    pub presentation: Option<FollowerPresentation>,
}

impl Layer for DragFollowerGhostView {
    type Layer = PresentationLayer;
}

impl View for DragFollowerGhostView {}
