use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;
use warcraft_api::HitPointsRegen;

#[derive(Clone, PartialEq)]
pub struct HitPointsRegenGainView {
    pub value: HitPointsRegen,
}

impl Layer for HitPointsRegenGainView {
    type Layer = PresentationLayer;
}

impl View for HitPointsRegenGainView {}
