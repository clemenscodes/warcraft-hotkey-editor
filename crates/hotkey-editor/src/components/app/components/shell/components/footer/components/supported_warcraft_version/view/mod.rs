use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;
use warcraft_api::WarcraftVersion;

#[derive(Clone, PartialEq)]
pub struct SupportedWarcraftVersionView {
    pub label: &'static str,
    pub version: WarcraftVersion,
}

impl Layer for SupportedWarcraftVersionView {
    type Layer = PresentationLayer;
}

impl View for SupportedWarcraftVersionView {}
