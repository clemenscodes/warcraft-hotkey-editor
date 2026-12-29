use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;
use hotkey_editor_application::statistics::Mana;
use hotkey_editor_application::statistics::regeneration::ManaRegeneration;

#[derive(Props, Clone, PartialEq)]
pub struct ManaRowView {
    pub value: Mana,
    pub regeneration: ManaRegeneration,
}

impl Layer for ManaRowView {
    type Layer = PresentationLayer;
}

impl View for ManaRowView {}
