use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct EmptyOverrideView {
    #[props(into)]
    pub message: String,
}

impl Layer for EmptyOverrideView {
    type Layer = PresentationLayer;
}

impl View for EmptyOverrideView {}
