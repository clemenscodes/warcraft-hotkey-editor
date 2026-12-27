use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;
use warcraft_core_statistics::HitPointRegeneration;
use warcraft_core_statistics::HitPoints;
use warcraft_core_statistics::Mana;
use warcraft_core_statistics::ManaRegeneration;

#[derive(Clone, PartialEq)]
pub struct VitalityStatsHostView {
    pub hit_points: HitPoints,
    pub hit_points_regen: HitPointRegeneration,
    pub mana: Mana,
    pub mana_regen: ManaRegeneration,
}

impl Layer for VitalityStatsHostView {
    type Layer = PresentationLayer;
}

impl View for VitalityStatsHostView {}
