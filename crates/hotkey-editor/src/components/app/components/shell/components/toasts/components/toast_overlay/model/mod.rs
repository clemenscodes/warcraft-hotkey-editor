use super::view::ToastOverlayView;
use dioxus::prelude::{Callback, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use toast_application::toast::Toast;
use toast_application::toast::identifier::Identifier;

#[derive(Props, Clone, PartialEq)]
pub struct ToastOverlayModel {
    pub toasts: Vec<Toast>,
    pub on_remove: Callback<Identifier>,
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
