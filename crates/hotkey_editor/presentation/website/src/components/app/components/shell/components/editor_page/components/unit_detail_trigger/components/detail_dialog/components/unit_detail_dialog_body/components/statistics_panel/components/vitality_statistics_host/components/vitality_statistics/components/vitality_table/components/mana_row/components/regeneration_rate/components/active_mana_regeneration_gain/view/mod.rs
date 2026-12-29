use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct ActiveManaRegenerationGainView {
    #[props(into)]
    pub text: String,
}

impl Layer for ActiveManaRegenerationGainView {
    type Layer = PresentationLayer;
}

impl View for ActiveManaRegenerationGainView {}
