use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct StateLabelView {
    pub text: Option<String>,
}

impl Layer for StateLabelView {
    type Layer = PresentationLayer;
}

impl View for StateLabelView {}
