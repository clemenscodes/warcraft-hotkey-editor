use super::view::SuccessToastCardView;
use crate::components::app::components::shell::components::toasts::ToastRecord;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct SuccessToastCardModel {
    pub record: ToastRecord,
    pub on_remove: Callback<usize>,
}

impl From<&SuccessToastCardView> for SuccessToastCardModel {
    fn from(view: &SuccessToastCardView) -> Self {
        let SuccessToastCardView { record, on_remove } = view.clone();
        Self { record, on_remove }
    }
}

impl Layer for SuccessToastCardModel {
    type Layer = PresentationLayer;
}

impl Model for SuccessToastCardModel {
    type View = SuccessToastCardView;
}
