use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;
use warcraft_api::HitPointsRegen;

#[derive(Clone, PartialEq)]
pub struct RegenerationGainView {
    pub value: HitPointsRegen,
}

impl Layer for RegenerationGainView {
    type Layer = PresentationLayer;
}

impl View for RegenerationGainView {}
