use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;
use warcraft_api::{AttackType, DefenseType};

#[derive(Clone, PartialEq)]
pub struct AttackMatchupView {
    pub defense_type: DefenseType,
    pub attack_type: AttackType,
}

impl Layer for AttackMatchupView {
    type Layer = PresentationLayer;
}

impl View for AttackMatchupView {}
