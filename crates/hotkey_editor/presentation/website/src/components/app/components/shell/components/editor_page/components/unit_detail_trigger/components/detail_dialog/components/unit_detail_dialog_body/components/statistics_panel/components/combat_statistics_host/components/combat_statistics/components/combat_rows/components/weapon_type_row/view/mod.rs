use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;
use hotkey_editor_application::combat::AttackType;

#[derive(Props, Clone, PartialEq)]
pub struct WeaponTypeRowView {
    pub value: AttackType,
}

impl Layer for WeaponTypeRowView {
    type Layer = PresentationLayer;
}

impl View for WeaponTypeRowView {}
