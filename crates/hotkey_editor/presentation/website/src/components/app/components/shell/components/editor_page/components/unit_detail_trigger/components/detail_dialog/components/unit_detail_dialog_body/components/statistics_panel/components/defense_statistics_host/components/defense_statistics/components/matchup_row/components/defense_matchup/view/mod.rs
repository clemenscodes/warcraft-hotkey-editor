use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;
use warcraft_core_combat::AttackType;
use warcraft_core_combat::DefenseType;

#[derive(Props, Clone, PartialEq)]
pub struct DefenseMatchupView {
    pub attack_type: AttackType,
    pub defense_type: DefenseType,
}

impl Layer for DefenseMatchupView {
    type Layer = PresentationLayer;
}

impl View for DefenseMatchupView {}
