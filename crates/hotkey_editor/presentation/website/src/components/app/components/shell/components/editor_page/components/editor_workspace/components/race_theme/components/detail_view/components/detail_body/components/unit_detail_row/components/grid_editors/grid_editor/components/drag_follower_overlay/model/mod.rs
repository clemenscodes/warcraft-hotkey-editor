use super::view::DragFollowerOverlayView;
use crate::services::drag_state::DragFollower;
use dioxus::prelude::Signal;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct DragFollowerOverlayModel {
    pub drag_follower: Signal<Option<DragFollower>>,
    pub visibility: bool,
}

impl From<&DragFollowerOverlayView> for DragFollowerOverlayModel {
    fn from(view: &DragFollowerOverlayView) -> Self {
        let DragFollowerOverlayView {
            drag_follower,
            visibility,
        } = view.clone();
        Self {
            drag_follower,
            visibility,
        }
    }
}

impl Layer for DragFollowerOverlayModel {
    type Layer = PresentationLayer;
}

impl Model for DragFollowerOverlayModel {
    type View = DragFollowerOverlayView;
}
