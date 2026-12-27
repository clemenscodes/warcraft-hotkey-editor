use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;
use warcraft_api::AttackType;
use warcraft_api::{AttackRange, AttackSpeed, DamagePerSecond, DamageRange};

#[derive(Clone, PartialEq)]
pub struct CombatRowsView {
    pub damage: DamageRange,
    pub range: AttackRange,
    pub speed: AttackSpeed,
    pub damage_per_second: Option<DamagePerSecond>,
    pub attack_type: AttackType,
}

impl Layer for CombatRowsView {
    type Layer = PresentationLayer;
}

impl View for CombatRowsView {}
