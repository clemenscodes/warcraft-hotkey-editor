use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct ToastCloseView {
    pub id: usize,
    pub on_remove: Callback<usize>,
}

impl Layer for ToastCloseView {
    type Layer = PresentationLayer;
}

impl View for ToastCloseView {}
