use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct CreditLineView {
    pub leading_text: &'static str,
    pub tail: &'static str,
    pub heart: &'static str,
}

impl Layer for CreditLineView {
    type Layer = PresentationLayer;
}

impl View for CreditLineView {}
