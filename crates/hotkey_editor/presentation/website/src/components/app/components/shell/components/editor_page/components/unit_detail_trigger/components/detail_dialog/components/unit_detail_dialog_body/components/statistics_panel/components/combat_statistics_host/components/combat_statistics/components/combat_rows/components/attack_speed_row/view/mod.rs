use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;
use hotkey_editor_application::statistics::attack::AttackSpeed;

#[derive(Props, Clone, PartialEq)]
pub struct AttackSpeedRowView {
    pub value: AttackSpeed,
}

impl Layer for AttackSpeedRowView {
    type Layer = PresentationLayer;
}

impl View for AttackSpeedRowView {}
