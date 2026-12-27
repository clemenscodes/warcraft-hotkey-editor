use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;
use warcraft_api::{HitPoints, HitPointsRegen, Mana, ManaRegen};

#[derive(Clone, PartialEq)]
pub struct VitalityStatsHostView {
    pub hit_points: HitPoints,
    pub hit_points_regen: HitPointsRegen,
    pub mana: Mana,
    pub mana_regen: ManaRegen,
}

impl Layer for VitalityStatsHostView {
    type Layer = PresentationLayer;
}

impl View for VitalityStatsHostView {}
