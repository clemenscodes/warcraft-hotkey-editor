use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct CardNameView {
    #[props(into)]
    pub name: String,
}

impl Layer for CardNameView {
    type Layer = PresentationLayer;
}

impl View for CardNameView {}
