use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;
use warcraft_api::{AttackType, DefenseType};

#[derive(Clone, PartialEq)]
pub struct DefenseMatchupView {
    pub attack_type: AttackType,
    pub defense_type: DefenseType,
}

impl Layer for DefenseMatchupView {
    type Layer = PresentationLayer;
}

impl View for DefenseMatchupView {}
