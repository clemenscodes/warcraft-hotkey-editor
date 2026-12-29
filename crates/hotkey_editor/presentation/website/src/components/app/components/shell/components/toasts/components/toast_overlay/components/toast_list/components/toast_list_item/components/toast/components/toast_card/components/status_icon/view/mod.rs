use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct StatusIconView {
    pub icon: &'static str,
}

impl Layer for StatusIconView {
    type Layer = PresentationLayer;
}

impl View for StatusIconView {}
