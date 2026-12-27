use super::view::DefenseMatchupView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;
use warcraft_api::{AttackType, DefenseType};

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
