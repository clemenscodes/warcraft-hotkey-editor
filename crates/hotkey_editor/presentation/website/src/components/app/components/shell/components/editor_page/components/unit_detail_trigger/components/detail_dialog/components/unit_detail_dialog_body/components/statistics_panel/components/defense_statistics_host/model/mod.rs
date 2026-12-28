use super::view::DefenseStatisticsHostView;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_core_combat::DefenseType;
use warcraft_core_statistics::ArmorFigure;
use warcraft_core_statistics::EffectiveHitPoints;
use warcraft_core_statistics::Evasion;

#[derive(Clone, PartialEq)]
pub struct DefenseStatisticsHostModel {
    pub armor: ArmorFigure,
    pub defense_type: DefenseType,
    pub effective_hit_points: EffectiveHitPoints,
    pub evasion: Evasion,
}

impl From<&DefenseStatisticsHostView> for DefenseStatisticsHostModel {
    fn from(view: &DefenseStatisticsHostView) -> Self {
        let DefenseStatisticsHostView {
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

impl Layer for DefenseStatisticsHostModel {
    type Layer = PresentationLayer;
}

impl Model for DefenseStatisticsHostModel {
    type View = DefenseStatisticsHostView;
}
