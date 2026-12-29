use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct ToastContentView {
    pub title: String,
    pub description: Option<String>,
}

impl Layer for ToastContentView {
    type Layer = PresentationLayer;
}

impl View for ToastContentView {}
