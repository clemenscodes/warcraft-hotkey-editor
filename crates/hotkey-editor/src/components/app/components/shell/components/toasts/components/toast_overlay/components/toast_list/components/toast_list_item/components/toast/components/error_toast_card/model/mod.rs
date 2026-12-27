use super::view::ErrorToastCardView;
use crate::components::app::components::shell::components::toasts::ToastRecord;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct ErrorToastCardModel {
    pub record: ToastRecord,
    pub on_remove: Callback<usize>,
}

impl From<&ErrorToastCardView> for ErrorToastCardModel {
    fn from(view: &ErrorToastCardView) -> Self {
        let ErrorToastCardView { record, on_remove } = view.clone();
        Self { record, on_remove }
    }
}

impl Layer for ErrorToastCardModel {
    type Layer = PresentationLayer;
}

impl Model for ErrorToastCardModel {
    type View = ErrorToastCardView;
}
