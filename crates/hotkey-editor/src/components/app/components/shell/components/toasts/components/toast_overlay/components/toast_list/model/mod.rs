use super::view::ToastListView;
use dioxus::prelude::{Callback, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use toast_application::toast::Toast;
use toast_application::toast::identifier::Identifier;

#[derive(Props, Clone, PartialEq)]
pub struct ToastListModel {
    pub toasts: Vec<Toast>,
    pub on_remove: Callback<Identifier>,
}

impl From<&ToastListView> for ToastListModel {
    fn from(view: &ToastListView) -> Self {
        let ToastListView { toasts, on_remove } = view.clone();
        Self { toasts, on_remove }
    }
}

impl Layer for ToastListModel {
    type Layer = PresentationLayer;
}

impl Model for ToastListModel {
    type View = ToastListView;
}
