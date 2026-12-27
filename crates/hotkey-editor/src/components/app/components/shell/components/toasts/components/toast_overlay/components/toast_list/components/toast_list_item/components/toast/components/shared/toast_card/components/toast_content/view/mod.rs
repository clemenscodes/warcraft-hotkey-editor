use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct ToastContentView {
    pub title: String,
    pub description: Option<String>,
}

impl Layer for ToastContentView {
    type Layer = PresentationLayer;
}

impl View for ToastContentView {}
