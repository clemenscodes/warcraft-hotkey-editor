use super::view::DropTargetOverlayView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct DropTargetOverlayModel {
    pub active: bool,
}

impl From<&DropTargetOverlayView> for DropTargetOverlayModel {
    fn from(view: &DropTargetOverlayView) -> Self {
        let DropTargetOverlayView { active } = view.clone();
        Self { active }
    }
}

impl Layer for DropTargetOverlayModel {
    type Layer = PresentationLayer;
}

impl Model for DropTargetOverlayModel {
    type View = DropTargetOverlayView;
}
