use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct RegenerationHeadingView {
    pub text: &'static str,
}

impl Layer for RegenerationHeadingView {
    type Layer = PresentationLayer;
}

impl View for RegenerationHeadingView {}
