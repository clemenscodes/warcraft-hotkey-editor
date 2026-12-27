use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;
use warcraft_api::DefenseType;
use warcraft_api::{ArmorFigure as Armor, EffectiveHitPoints, Evasion};

#[derive(Clone, PartialEq)]
pub struct DefenseStatsHostView {
    pub armor: Armor,
    pub defense_type: DefenseType,
    pub effective_hit_points: EffectiveHitPoints,
    pub evasion: Evasion,
}

impl Layer for DefenseStatsHostView {
    type Layer = PresentationLayer;
}

impl View for DefenseStatsHostView {}
