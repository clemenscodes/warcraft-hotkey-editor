use super::view::BlockedDropTargetOverlayView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct BlockedDropTargetOverlayModel {
    pub active: bool,
}

impl From<&BlockedDropTargetOverlayView> for BlockedDropTargetOverlayModel {
    fn from(view: &BlockedDropTargetOverlayView) -> Self {
        let BlockedDropTargetOverlayView { active } = view.clone();
        Self { active }
    }
}

impl Layer for BlockedDropTargetOverlayModel {
    type Layer = PresentationLayer;
}

impl Model for BlockedDropTargetOverlayModel {
    type View = BlockedDropTargetOverlayView;
}
