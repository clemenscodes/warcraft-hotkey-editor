use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct EmptyDetailView {
    #[props(into)]
    pub prompt: String,
}

impl Layer for EmptyDetailView {
    type Layer = PresentationLayer;
}

impl View for EmptyDetailView {}
