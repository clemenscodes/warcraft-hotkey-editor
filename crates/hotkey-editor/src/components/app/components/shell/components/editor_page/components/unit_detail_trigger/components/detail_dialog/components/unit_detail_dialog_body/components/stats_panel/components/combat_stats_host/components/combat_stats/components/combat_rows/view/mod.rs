use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;
use warcraft_core_combat::AttackType;
use warcraft_core_statistics::AttackRange;
use warcraft_core_statistics::AttackSpeed;
use warcraft_core_statistics::DamageRange;
use warcraft_core_statistics::DamageRate;

#[derive(Clone, PartialEq)]
pub struct CombatRowsView {
    pub damage: DamageRange,
    pub range: AttackRange,
    pub speed: AttackSpeed,
    pub damage_per_second: Option<DamageRate>,
    pub attack_type: AttackType,
}

impl Layer for CombatRowsView {
    type Layer = PresentationLayer;
}

impl View for CombatRowsView {}
