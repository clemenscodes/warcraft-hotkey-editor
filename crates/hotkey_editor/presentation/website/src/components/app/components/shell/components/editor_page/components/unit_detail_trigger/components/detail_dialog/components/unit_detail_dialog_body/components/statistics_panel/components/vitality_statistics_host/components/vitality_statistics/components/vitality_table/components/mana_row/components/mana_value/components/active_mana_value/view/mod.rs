use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct ActiveManaValueView {
    #[props(into)]
    pub text: String,
}

impl Layer for ActiveManaValueView {
    type Layer = PresentationLayer;
}

impl View for ActiveManaValueView {}
