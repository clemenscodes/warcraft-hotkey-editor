use super::view::AttackMatchupView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;
use warcraft_api::{AttackType, DefenseType};

#[derive(Props, Clone, PartialEq)]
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
