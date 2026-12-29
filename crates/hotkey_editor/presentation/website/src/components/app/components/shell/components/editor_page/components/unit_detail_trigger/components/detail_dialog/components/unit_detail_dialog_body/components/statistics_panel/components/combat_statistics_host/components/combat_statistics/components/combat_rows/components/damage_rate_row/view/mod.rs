use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;
use hotkey_editor_application::statistics::damage::DamageRate;

#[derive(Props, Clone, PartialEq)]
pub struct DamageRateRowView {
    pub value: Option<DamageRate>,
}

impl Layer for DamageRateRowView {
    type Layer = PresentationLayer;
}

impl View for DamageRateRowView {}
