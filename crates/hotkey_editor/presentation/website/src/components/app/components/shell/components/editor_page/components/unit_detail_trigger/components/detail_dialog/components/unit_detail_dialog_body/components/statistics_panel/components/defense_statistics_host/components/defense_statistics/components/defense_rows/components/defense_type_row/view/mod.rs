use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;
use hotkey_editor_application::combat::DefenseType;

#[derive(Props, Clone, PartialEq)]
pub struct DefenseTypeRowView {
    pub value: DefenseType,
}

impl Layer for DefenseTypeRowView {
    type Layer = PresentationLayer;
}

impl View for DefenseTypeRowView {}
