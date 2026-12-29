use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;
use hotkey_editor_application::statistics::Mana;

#[derive(Props, Clone, PartialEq)]
pub struct ManaValueView {
    pub value: Mana,
}

impl Layer for ManaValueView {
    type Layer = PresentationLayer;
}

impl View for ManaValueView {}
