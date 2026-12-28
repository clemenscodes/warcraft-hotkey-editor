use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;
use warcraft_core_combat::AttackType;

#[derive(Props, Clone, PartialEq)]
pub struct DamageMatchupRowView {
    pub attack_type: AttackType,
}

impl Layer for DamageMatchupRowView {
    type Layer = PresentationLayer;
}

impl View for DamageMatchupRowView {}
