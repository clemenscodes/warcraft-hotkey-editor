use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;
use hotkey_editor_application::statistics::Evasion;

#[derive(Props, Clone, PartialEq)]
pub struct EvasionRowView {
    pub value: Evasion,
}

impl Layer for EvasionRowView {
    type Layer = PresentationLayer;
}

impl View for EvasionRowView {}
