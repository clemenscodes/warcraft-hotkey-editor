use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;
use warcraft_core_version::Version;

#[derive(Props, Clone, PartialEq)]
pub struct SupportedWarcraftVersionView {
    pub label: &'static str,
    pub version: Version,
}

impl Layer for SupportedWarcraftVersionView {
    type Layer = PresentationLayer;
}

impl View for SupportedWarcraftVersionView {}
