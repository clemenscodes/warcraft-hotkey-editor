use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;
use warcraft_core_statistics::HitPointRegeneration;

#[derive(Props, Clone, PartialEq)]
pub struct RegenerationGainView {
    pub value: HitPointRegeneration,
}

impl Layer for RegenerationGainView {
    type Layer = PresentationLayer;
}

impl View for RegenerationGainView {}
