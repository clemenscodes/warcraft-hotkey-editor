use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;
use warcraft_api::{HitPoints, HitPointsRegen};

#[derive(Clone, PartialEq)]
pub struct HitPointsRowView {
    pub value: HitPoints,
    pub regen: HitPointsRegen,
}

impl Layer for HitPointsRowView {
    type Layer = PresentationLayer;
}

impl View for HitPointsRowView {}
