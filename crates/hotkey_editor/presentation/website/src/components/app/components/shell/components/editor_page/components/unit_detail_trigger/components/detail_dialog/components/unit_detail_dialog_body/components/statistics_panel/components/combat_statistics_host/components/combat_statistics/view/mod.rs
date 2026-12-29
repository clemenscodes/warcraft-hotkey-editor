use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;
use hotkey_editor_application::statistics::attack::AttackStatistics;

#[derive(Props, Clone, PartialEq)]
pub struct CombatStatisticsView {
    pub attack: Option<AttackStatistics>,
}

impl Layer for CombatStatisticsView {
    type Layer = PresentationLayer;
}

impl View for CombatStatisticsView {}
