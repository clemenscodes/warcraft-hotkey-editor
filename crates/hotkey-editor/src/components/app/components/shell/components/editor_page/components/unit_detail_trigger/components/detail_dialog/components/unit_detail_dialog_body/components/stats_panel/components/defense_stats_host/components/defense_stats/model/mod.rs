use super::view::DefenseStatsView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_core_combat::DefenseType;
use warcraft_core_statistics::ArmorFigure;
use warcraft_core_statistics::EffectiveHitPoints;
use warcraft_core_statistics::Evasion;

#[derive(Props, Clone, PartialEq)]
pub struct DefenseStatsModel {
    pub armor: ArmorFigure,
    pub defense_type: DefenseType,
    pub effective_hit_points: EffectiveHitPoints,
    pub evasion: Evasion,
}

impl From<&DefenseStatsView> for DefenseStatsModel {
    fn from(view: &DefenseStatsView) -> Self {
        let DefenseStatsView {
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

impl Layer for DefenseStatsModel {
    type Layer = PresentationLayer;
}

impl Model for DefenseStatsModel {
    type View = DefenseStatsView;
}
