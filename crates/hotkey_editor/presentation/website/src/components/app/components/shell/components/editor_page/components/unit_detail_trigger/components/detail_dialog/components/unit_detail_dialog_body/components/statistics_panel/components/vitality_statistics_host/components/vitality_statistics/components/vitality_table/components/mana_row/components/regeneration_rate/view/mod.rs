use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;
use warcraft_core_statistics::ManaRegeneration;

#[derive(Props, Clone, PartialEq)]
pub struct RegenerationRateView {
    pub value: ManaRegeneration,
}

impl Layer for RegenerationRateView {
    type Layer = PresentationLayer;
}

impl View for RegenerationRateView {}
