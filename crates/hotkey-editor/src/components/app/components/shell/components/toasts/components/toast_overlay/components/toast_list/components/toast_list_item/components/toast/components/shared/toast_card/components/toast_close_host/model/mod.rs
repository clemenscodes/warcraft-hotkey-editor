use super::view::ToastCloseHostView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct ToastCloseHostModel {
    pub id: usize,
    pub on_remove: Callback<usize>,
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
