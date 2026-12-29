use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct SupportedWarcraftVersionView {
    pub label: &'static str,
    pub version: String,
}

impl Layer for SupportedWarcraftVersionView {
    type Layer = PresentationLayer;
}

impl View for SupportedWarcraftVersionView {}
