use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;
use warcraft_core_combat::DefenseType;
use warcraft_core_statistics::ArmorFigure;
use warcraft_core_statistics::EffectiveHitPoints;
use warcraft_core_statistics::Evasion;

#[derive(Props, Clone, PartialEq)]
pub struct DefenseStatisticsHostView {
    pub armor: ArmorFigure,
    pub defense_type: DefenseType,
    pub effective_hit_points: EffectiveHitPoints,
    pub evasion: Evasion,
}

impl Layer for DefenseStatisticsHostView {
    type Layer = PresentationLayer;
}

impl View for DefenseStatisticsHostView {}
