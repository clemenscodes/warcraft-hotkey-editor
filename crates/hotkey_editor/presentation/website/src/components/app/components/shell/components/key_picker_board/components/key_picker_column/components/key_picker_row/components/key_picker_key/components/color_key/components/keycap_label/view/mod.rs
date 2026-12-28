use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct KeycapLabelView {
    #[props(into)]
    pub label: String,
}

impl Layer for KeycapLabelView {
    type Layer = PresentationLayer;
}

impl View for KeycapLabelView {}
