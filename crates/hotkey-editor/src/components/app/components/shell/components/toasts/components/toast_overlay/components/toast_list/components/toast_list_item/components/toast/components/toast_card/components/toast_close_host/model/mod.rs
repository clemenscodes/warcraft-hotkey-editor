use super::view::ToastCloseHostView;
use dioxus::prelude::{Callback, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use toast_application::toast::identifier::Identifier;

#[derive(Props, Clone, PartialEq)]
pub struct ToastCloseHostModel {
    pub id: Identifier,
    pub on_remove: Callback<Identifier>,
}

impl From<&ToastCloseHostView> for ToastCloseHostModel {
    fn from(view: &ToastCloseHostView) -> Self {
        let ToastCloseHostView { id, on_remove } = view.clone();
        Self { id, on_remove }
    }
}

impl Layer for ToastCloseHostModel {
    type Layer = PresentationLayer;
}

impl Model for ToastCloseHostModel {
    type View = ToastCloseHostView;
}
