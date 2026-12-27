use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;
use warcraft_api::AttackStatistics;

#[derive(Clone, PartialEq)]
pub struct CombatStatsView {
    pub attack: Option<AttackStatistics>,
}

impl Layer for CombatStatsView {
    type Layer = PresentationLayer;
}

impl View for CombatStatsView {}
