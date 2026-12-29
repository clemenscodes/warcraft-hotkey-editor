use super::view::AttackMatchupView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
use hotkey_editor_application::combat::AttackType;
use hotkey_editor_application::combat::DefenseType;

#[derive(Clone, PartialEq)]
pub struct AttackMatchupModel {
    pub defense_type: DefenseType,
    pub attack_type: AttackType,
}

impl From<&AttackMatchupView> for AttackMatchupModel {
    fn from(view: &AttackMatchupView) -> Self {
        let AttackMatchupView {
            defense_type,
            attack_type,
        } = view.clone();
        Self {
            defense_type,
            attack_type,
        }
    }
}

impl Layer for AttackMatchupModel {
    type Layer = PresentationLayer;
}

impl Model for AttackMatchupModel {
    type View = AttackMatchupView;
}
