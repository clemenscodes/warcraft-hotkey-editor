use super::view::ToastView;
use dioxus::prelude::{Callback, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use toast_application::toast::Toast;
use toast_application::toast::identifier::Identifier;

#[derive(Props, Clone, PartialEq)]
pub struct ToastModel {
    pub record: Toast,
    pub on_remove: Callback<Identifier>,
}

impl From<&ToastView> for ToastModel {
    fn from(view: &ToastView) -> Self {
        let ToastView { record, on_remove } = view.clone();
        Self { record, on_remove }
    }
}

impl Layer for ToastModel {
    type Layer = PresentationLayer;
}

impl Model for ToastModel {
    type View = ToastView;
}
