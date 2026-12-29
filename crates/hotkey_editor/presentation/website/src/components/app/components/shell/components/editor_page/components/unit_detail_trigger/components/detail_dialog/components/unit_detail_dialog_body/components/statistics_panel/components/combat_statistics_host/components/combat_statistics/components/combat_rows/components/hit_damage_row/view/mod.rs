use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;
use hotkey_editor_application::statistics::damage::DamageRange;

#[derive(Props, Clone, PartialEq)]
pub struct HitDamageRowView {
    pub value: DamageRange,
}

impl Layer for HitDamageRowView {
    type Layer = PresentationLayer;
}

impl View for HitDamageRowView {}
