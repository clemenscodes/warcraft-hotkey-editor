use super::view::InfoToastCardView;
use crate::components::app::components::shell::components::toasts::ToastRecord;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct InfoToastCardModel {
    pub record: ToastRecord,
    pub on_remove: Callback<usize>,
}

impl From<&InfoToastCardView> for InfoToastCardModel {
    fn from(view: &InfoToastCardView) -> Self {
        let InfoToastCardView { record, on_remove } = view.clone();
        Self { record, on_remove }
    }
}

impl Layer for InfoToastCardModel {
    type Layer = PresentationLayer;
}

impl Model for InfoToastCardModel {
    type View = InfoToastCardView;
}
