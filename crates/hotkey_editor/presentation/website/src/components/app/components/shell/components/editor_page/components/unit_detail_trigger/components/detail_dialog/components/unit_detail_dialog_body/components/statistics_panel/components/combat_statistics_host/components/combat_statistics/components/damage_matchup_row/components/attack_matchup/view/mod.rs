use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;
use hotkey_editor_application::combat::AttackType;
use hotkey_editor_application::combat::DefenseType;

#[derive(Props, Clone, PartialEq)]
pub struct AttackMatchupView {
    pub defense_type: DefenseType,
    pub attack_type: AttackType,
}

impl Layer for AttackMatchupView {
    type Layer = PresentationLayer;
}

impl View for AttackMatchupView {}
