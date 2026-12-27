use super::view::ToastListItemView;
use crate::components::app::components::shell::components::toasts::ToastRecord;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct ToastListItemModel {
    pub record: ToastRecord,
    pub on_remove: Callback<usize>,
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
