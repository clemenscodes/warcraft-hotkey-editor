use super::view::DefenseMatchupView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_core_combat::AttackType;
use warcraft_core_combat::DefenseType;

#[derive(Props, Clone, PartialEq)]
pub struct DefenseMatchupModel {
    pub attack_type: AttackType,
    pub defense_type: DefenseType,
}

impl From<&DefenseMatchupView> for DefenseMatchupModel {
    fn from(view: &DefenseMatchupView) -> Self {
        let DefenseMatchupView {
            attack_type,
            defense_type,
        } = view.clone();
        Self {
            attack_type,
            defense_type,
        }
    }
}

impl Layer for DefenseMatchupModel {
    type Layer = PresentationLayer;
}

impl Model for DefenseMatchupModel {
    type View = DefenseMatchupView;
}
