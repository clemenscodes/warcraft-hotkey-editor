use super::view::DefenseStatisticsHostView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
use hotkey_editor_application::combat::DefenseType;
use hotkey_editor_application::statistics::ArmorFigure;
use hotkey_editor_application::statistics::EffectiveHitPoints;
use hotkey_editor_application::statistics::Evasion;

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
