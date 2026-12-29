use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;
use hotkey_editor_application::combat::AttackType;

#[derive(Props, Clone, PartialEq)]
pub struct DamageMatchupRowView {
    pub attack_type: AttackType,
}

impl Layer for DamageMatchupRowView {
    type Layer = PresentationLayer;
}

impl View for DamageMatchupRowView {}
