use super::view::DefenseStatsHostView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_core_combat::DefenseType;
use warcraft_core_statistics::ArmorFigure;
use warcraft_core_statistics::EffectiveHitPoints;
use warcraft_core_statistics::Evasion;

#[derive(Props, Clone, PartialEq)]
pub struct DefenseStatsHostModel {
    pub armor: ArmorFigure,
    pub defense_type: DefenseType,
    pub effective_hit_points: EffectiveHitPoints,
    pub evasion: Evasion,
}

impl From<&DefenseStatsHostView> for DefenseStatsHostModel {
    fn from(view: &DefenseStatsHostView) -> Self {
        let DefenseStatsHostView {
            armor,
            defense_type,
            effective_hit_points,
            evasion,
        } = view.clone();
        Self {
            armor,
            defense_type,
            effective_hit_points,
            evasion,
        }
    }
}

impl Layer for DefenseStatsHostModel {
    type Layer = PresentationLayer;
}

impl Model for DefenseStatsHostModel {
    type View = DefenseStatsHostView;
}
