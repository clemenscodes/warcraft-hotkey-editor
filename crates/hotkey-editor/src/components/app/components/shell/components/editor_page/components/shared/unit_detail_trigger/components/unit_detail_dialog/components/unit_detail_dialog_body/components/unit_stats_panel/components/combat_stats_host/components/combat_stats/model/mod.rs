use super::view::CombatStatsView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;
use warcraft_api::AttackStatistics;

#[derive(Props, Clone, PartialEq)]
pub struct CombatStatsModel {
    pub attack: Option<AttackStatistics>,
}

impl From<&CombatStatsView> for CombatStatsModel {
    fn from(view: &CombatStatsView) -> Self {
        let CombatStatsView { attack } = view.clone();
        Self { attack }
    }
}

impl Layer for CombatStatsModel {
    type Layer = PresentationLayer;
}

impl Model for CombatStatsModel {
    type View = CombatStatsView;
}
