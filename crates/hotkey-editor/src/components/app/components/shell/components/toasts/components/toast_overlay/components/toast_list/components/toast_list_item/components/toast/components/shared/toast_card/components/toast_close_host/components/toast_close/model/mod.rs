use super::view::ToastCloseView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct ToastCloseModel {
    pub id: usize,
    pub on_remove: Callback<usize>,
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
