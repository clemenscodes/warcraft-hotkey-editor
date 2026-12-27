use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct ToastTitleView {
    pub title: String,
}

impl Layer for ToastTitleView {
    type Layer = PresentationLayer;
}

impl View for ToastTitleView {}
