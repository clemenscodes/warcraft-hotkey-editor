use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;
use warcraft_api::EffectiveHitPoints;

#[derive(Clone, PartialEq)]
pub struct EffectiveHitPointsRowView {
    pub value: EffectiveHitPoints,
}

impl Layer for EffectiveHitPointsRowView {
    type Layer = PresentationLayer;
}

impl View for EffectiveHitPointsRowView {}
