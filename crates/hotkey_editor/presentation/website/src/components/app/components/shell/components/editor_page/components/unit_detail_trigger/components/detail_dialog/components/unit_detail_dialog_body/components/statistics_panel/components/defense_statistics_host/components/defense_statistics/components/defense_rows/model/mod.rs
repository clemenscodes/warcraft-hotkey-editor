use super::view::DefenseRowsView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
use hotkey_editor_application::combat::DefenseType;
use hotkey_editor_application::statistics::ArmorFigure;
use hotkey_editor_application::statistics::EffectiveHitPoints;
use hotkey_editor_application::statistics::Evasion;

#[derive(Clone, PartialEq)]
pub struct DefenseRowsModel {
    pub armor: ArmorFigure,
    pub defense_type: DefenseType,
    pub effective_hit_points: EffectiveHitPoints,
    pub evasion: Evasion,
}

impl From<&DefenseRowsView> for DefenseRowsModel {
    fn from(view: &DefenseRowsView) -> Self {
        let DefenseRowsView {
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

impl Layer for DefenseRowsModel {
    type Layer = PresentationLayer;
}

impl Model for DefenseRowsModel {
    type View = DefenseRowsView;
}
