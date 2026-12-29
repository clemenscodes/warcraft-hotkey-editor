use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct NameLineView {
    #[props(into)]
    pub text: String,
    pub link_state: bool,
}

impl Layer for NameLineView {
    type Layer = PresentationLayer;
}

impl View for NameLineView {}
