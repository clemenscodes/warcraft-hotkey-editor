use crate::services::drag_state::DragFollower;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct DragFollowerOverlayView {
    pub drag_follower: Signal<Option<DragFollower>>,
    pub visible: bool,
}

impl Layer for DragFollowerOverlayView {
    type Layer = PresentationLayer;
}

impl View for DragFollowerOverlayView {}
