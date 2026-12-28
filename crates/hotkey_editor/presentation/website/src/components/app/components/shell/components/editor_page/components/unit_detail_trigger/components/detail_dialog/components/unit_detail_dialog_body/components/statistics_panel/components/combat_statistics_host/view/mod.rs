use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;
use warcraft_core_statistics::AttackStatistics;

#[derive(Props, Clone, PartialEq)]
pub struct CombatStatisticsHostView {
    pub attack: Option<AttackStatistics>,
}

impl Layer for CombatStatisticsHostView {
    type Layer = PresentationLayer;
}

impl View for CombatStatisticsHostView {}
