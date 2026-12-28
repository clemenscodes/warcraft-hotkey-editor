use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;
use warcraft_core_combat::AttackType;
use warcraft_core_combat::DefenseType;

#[derive(Props, Clone, PartialEq)]
pub struct AttackMatchupView {
    pub defense_type: DefenseType,
    pub attack_type: AttackType,
}

impl Layer for AttackMatchupView {
    type Layer = PresentationLayer;
}

impl View for AttackMatchupView {}
