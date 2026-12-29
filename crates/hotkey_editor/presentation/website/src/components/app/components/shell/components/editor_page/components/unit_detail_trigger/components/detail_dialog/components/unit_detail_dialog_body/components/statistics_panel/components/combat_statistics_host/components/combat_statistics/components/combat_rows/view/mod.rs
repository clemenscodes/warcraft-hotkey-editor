use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;
use hotkey_editor_application::combat::AttackType;
use hotkey_editor_application::statistics::attack::AttackRange;
use hotkey_editor_application::statistics::attack::AttackSpeed;
use hotkey_editor_application::statistics::damage::DamageRange;
use hotkey_editor_application::statistics::damage::DamageRate;

#[derive(Props, Clone, PartialEq)]
pub struct CombatRowsView {
    pub damage: DamageRange,
    pub range: AttackRange,
    pub speed: AttackSpeed,
    pub damage_rate: Option<DamageRate>,
    pub attack_type: AttackType,
}

impl Layer for CombatRowsView {
    type Layer = PresentationLayer;
}

impl View for CombatRowsView {}
