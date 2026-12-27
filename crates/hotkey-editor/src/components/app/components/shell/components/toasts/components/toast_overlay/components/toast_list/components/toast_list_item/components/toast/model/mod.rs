use super::view::ToastView;
use crate::components::app::components::shell::components::toasts::ToastRecord;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct ToastModel {
    pub record: ToastRecord,
    pub on_remove: Callback<usize>,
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
