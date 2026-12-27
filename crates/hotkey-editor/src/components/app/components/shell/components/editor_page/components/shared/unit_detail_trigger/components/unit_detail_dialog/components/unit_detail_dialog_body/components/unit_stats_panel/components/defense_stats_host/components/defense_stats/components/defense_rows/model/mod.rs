use super::view::DefenseRowsView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;
use warcraft_api::DefenseType;
use warcraft_api::{ArmorFigure as Armor, EffectiveHitPoints, Evasion};

#[derive(Props, Clone, PartialEq)]
pub struct DefenseRowsModel {
    pub armor: Armor,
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
