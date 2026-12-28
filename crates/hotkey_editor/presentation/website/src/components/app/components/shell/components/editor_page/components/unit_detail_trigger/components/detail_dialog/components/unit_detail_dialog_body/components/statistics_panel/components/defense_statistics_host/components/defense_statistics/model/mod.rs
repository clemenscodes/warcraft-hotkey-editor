use super::view::DefenseStatisticsView;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_core_combat::DefenseType;
use warcraft_core_statistics::ArmorFigure;
use warcraft_core_statistics::EffectiveHitPoints;
use warcraft_core_statistics::Evasion;

#[derive(Clone, PartialEq)]
pub struct DefenseStatisticsModel {
    pub armor: ArmorFigure,
    pub defense_type: DefenseType,
    pub effective_hit_points: EffectiveHitPoints,
    pub evasion: Evasion,
}

impl From<&DefenseStatisticsView> for DefenseStatisticsModel {
    fn from(view: &DefenseStatisticsView) -> Self {
        let DefenseStatisticsView {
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

impl Layer for DefenseStatisticsModel {
    type Layer = PresentationLayer;
}

impl Model for DefenseStatisticsModel {
    type View = DefenseStatisticsView;
}
