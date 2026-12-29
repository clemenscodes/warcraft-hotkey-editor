use crate::services::drag_state::DragFollower;
use dioxus::prelude::{Props, Signal};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct DragFollowerOverlayView {
    pub drag_follower: Signal<Option<DragFollower>>,
    #[props(default)]
    pub visibility: bool,
}

impl Layer for DragFollowerOverlayView {
    type Layer = PresentationLayer;
}

impl View for DragFollowerOverlayView {}
