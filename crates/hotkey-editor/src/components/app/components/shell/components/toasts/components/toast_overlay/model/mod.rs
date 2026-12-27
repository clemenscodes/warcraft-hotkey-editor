use super::view::ToastOverlayView;
use crate::components::app::components::shell::components::toasts::ToastRecord;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct ToastOverlayModel {
    pub toasts: Vec<ToastRecord>,
    pub on_remove: Callback<usize>,
}

impl From<&ToastOverlayView> for ToastOverlayModel {
    fn from(view: &ToastOverlayView) -> Self {
        let ToastOverlayView { toasts, on_remove } = view.clone();
        Self { toasts, on_remove }
    }
}

impl Layer for ToastOverlayModel {
    type Layer = PresentationLayer;
}

impl Model for ToastOverlayModel {
    type View = ToastOverlayView;
}
