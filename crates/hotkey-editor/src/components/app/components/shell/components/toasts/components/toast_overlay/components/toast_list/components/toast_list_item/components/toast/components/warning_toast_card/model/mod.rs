use super::view::WarningToastCardView;
use crate::components::app::components::shell::components::toasts::ToastRecord;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct WarningToastCardModel {
    pub record: ToastRecord,
    pub on_remove: Callback<usize>,
}

impl From<&WarningToastCardView> for WarningToastCardModel {
    fn from(view: &WarningToastCardView) -> Self {
        let WarningToastCardView { record, on_remove } = view.clone();
        Self { record, on_remove }
    }
}

impl Layer for WarningToastCardModel {
    type Layer = PresentationLayer;
}

impl Model for WarningToastCardModel {
    type View = WarningToastCardView;
}
