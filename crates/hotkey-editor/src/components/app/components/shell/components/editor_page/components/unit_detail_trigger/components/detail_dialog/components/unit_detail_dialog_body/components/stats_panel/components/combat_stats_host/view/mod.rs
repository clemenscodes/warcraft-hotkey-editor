use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;
use warcraft_core_statistics::AttackStatistics;

#[derive(Clone, PartialEq)]
pub struct CombatStatsHostView {
    pub attack: Option<AttackStatistics>,
}

impl Layer for CombatStatsHostView {
    type Layer = PresentationLayer;
}

impl View for CombatStatsHostView {}
