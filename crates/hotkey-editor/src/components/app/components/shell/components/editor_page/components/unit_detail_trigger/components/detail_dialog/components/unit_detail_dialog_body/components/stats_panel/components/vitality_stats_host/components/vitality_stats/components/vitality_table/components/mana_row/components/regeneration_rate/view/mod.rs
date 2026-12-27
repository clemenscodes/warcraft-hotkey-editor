use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;
use warcraft_api::ManaRegen;

#[derive(Clone, PartialEq)]
pub struct RegenerationRateView {
    pub value: ManaRegen,
}

impl Layer for RegenerationRateView {
    type Layer = PresentationLayer;
}

impl View for RegenerationRateView {}
