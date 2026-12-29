use super::view::ToastOverlayView;
use dioxus::prelude::Callback;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
use toast_application::toast::Toast;
use toast_application::toast::identifier::Identifier;

#[derive(Clone, PartialEq)]
pub struct ToastOverlayModel {
    pub toasts: Vec<Toast>,
    pub remove_handler: Callback<Identifier>,
}

impl From<&ToastOverlayView> for ToastOverlayModel {
    fn from(view: &ToastOverlayView) -> Self {
        let ToastOverlayView {
            toasts,
            remove_handler,
        } = view.clone();
        Self {
            toasts,
            remove_handler,
        }
    }
}

impl Layer for ToastOverlayModel {
    type Layer = PresentationLayer;
}

impl Model for ToastOverlayModel {
    type View = ToastOverlayView;
}
