use super::view::ToastListItemView;
use dioxus::prelude::{Callback, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use toast_application::toast::Toast;
use toast_application::toast::identifier::Identifier;

#[derive(Props, Clone, PartialEq)]
pub struct ToastListItemModel {
    pub record: Toast,
    pub on_remove: Callback<Identifier>,
}

impl From<&ToastListItemView> for ToastListItemModel {
    fn from(view: &ToastListItemView) -> Self {
        let ToastListItemView { record, on_remove } = view.clone();
        Self { record, on_remove }
    }
}

impl Layer for ToastListItemModel {
    type Layer = PresentationLayer;
}

impl Model for ToastListItemModel {
    type View = ToastListItemView;
}
