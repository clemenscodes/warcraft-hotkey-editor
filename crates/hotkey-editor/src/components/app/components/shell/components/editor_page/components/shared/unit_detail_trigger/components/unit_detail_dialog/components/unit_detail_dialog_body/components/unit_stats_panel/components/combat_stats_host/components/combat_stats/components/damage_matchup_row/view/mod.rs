use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;
use warcraft_api::AttackType;

#[derive(Clone, PartialEq)]
pub struct DamageMatchupRowView {
    pub attack_type: AttackType,
}

impl Layer for DamageMatchupRowView {
    type Layer = PresentationLayer;
}

impl View for DamageMatchupRowView {}
