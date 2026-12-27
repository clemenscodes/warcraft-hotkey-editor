use crate::components::app::components::shell::components::toasts::ToastRecord;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct SuccessToastCardView {
    pub record: ToastRecord,
    pub on_remove: Callback<usize>,
}

impl Layer for SuccessToastCardView {
    type Layer = PresentationLayer;
}

impl View for SuccessToastCardView {}
