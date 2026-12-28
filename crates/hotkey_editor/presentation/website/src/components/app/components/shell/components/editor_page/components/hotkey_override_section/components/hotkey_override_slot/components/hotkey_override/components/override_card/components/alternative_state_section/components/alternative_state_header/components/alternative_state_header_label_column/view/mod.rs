use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct AlternativeStateHeaderLabelColumnView {
    pub text: Option<String>,
}

impl Layer for AlternativeStateHeaderLabelColumnView {
    type Layer = PresentationLayer;
}

impl View for AlternativeStateHeaderLabelColumnView {}
