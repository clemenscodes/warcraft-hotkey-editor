use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct EmptyUnitDetailView {
    #[props(into)]
    pub message: String,
}

impl Layer for EmptyUnitDetailView {
    type Layer = PresentationLayer;
}

impl View for EmptyUnitDetailView {}
