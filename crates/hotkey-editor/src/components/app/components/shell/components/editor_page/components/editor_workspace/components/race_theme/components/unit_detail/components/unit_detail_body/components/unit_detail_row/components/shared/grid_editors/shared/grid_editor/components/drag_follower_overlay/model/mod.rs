use super::view::DragFollowerOverlayView;
use crate::services::drag_state::DragFollower;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct DragFollowerOverlayModel {
    pub drag_follower: Signal<Option<DragFollower>>,
    #[props(default)]
    pub visible: bool,
}

impl From<&DragFollowerOverlayView> for DragFollowerOverlayModel {
    fn from(view: &DragFollowerOverlayView) -> Self {
        let DragFollowerOverlayView {
            drag_follower,
            visible,
        } = view.clone();
        Self {
            drag_follower,
            visible,
        }
    }
}

impl Layer for DragFollowerOverlayModel {
    type Layer = PresentationLayer;
}

impl Model for DragFollowerOverlayModel {
    type View = DragFollowerOverlayView;
}
