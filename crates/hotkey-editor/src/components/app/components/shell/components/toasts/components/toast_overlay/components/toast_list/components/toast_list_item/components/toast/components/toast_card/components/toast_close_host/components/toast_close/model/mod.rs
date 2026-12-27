use super::view::ToastCloseView;
use dioxus::prelude::{Callback, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use toast_application::toast::identifier::Identifier;

#[derive(Props, Clone, PartialEq)]
pub struct ToastCloseModel {
    pub id: Identifier,
    pub on_remove: Callback<Identifier>,
}

impl From<&ToastCloseView> for ToastCloseModel {
    fn from(view: &ToastCloseView) -> Self {
        let ToastCloseView { id, on_remove } = view.clone();
        Self { id, on_remove }
    }
}

impl Layer for ToastCloseModel {
    type Layer = PresentationLayer;
}

impl Model for ToastCloseModel {
    type View = ToastCloseView;
}
