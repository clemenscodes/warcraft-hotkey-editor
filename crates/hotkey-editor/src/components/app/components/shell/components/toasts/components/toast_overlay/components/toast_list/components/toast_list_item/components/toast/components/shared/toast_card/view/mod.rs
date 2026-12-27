use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct ToastCardView {
    pub icon: &'static str,
    pub title: String,
    pub description: Option<String>,
    pub id: usize,
    pub on_remove: Callback<usize>,
}

impl Layer for ToastCardView {
    type Layer = PresentationLayer;
}

impl View for ToastCardView {}
