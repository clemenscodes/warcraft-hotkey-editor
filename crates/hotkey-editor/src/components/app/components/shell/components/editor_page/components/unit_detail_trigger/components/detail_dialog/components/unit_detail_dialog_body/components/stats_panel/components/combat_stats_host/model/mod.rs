use super::view::CombatStatsHostView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_core_statistics::AttackStatistics;

#[derive(Props, Clone, PartialEq)]
pub struct CombatStatsHostModel {
    pub attack: Option<AttackStatistics>,
}

impl From<&CombatStatsHostView> for CombatStatsHostModel {
    fn from(view: &CombatStatsHostView) -> Self {
        let CombatStatsHostView { attack } = view.clone();
        Self { attack }
    }
}

impl Layer for CombatStatsHostModel {
    type Layer = PresentationLayer;
}

impl Model for CombatStatsHostModel {
    type View = CombatStatsHostView;
}
