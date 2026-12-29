use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;
use hotkey_editor_application::statistics::regeneration::ManaRegeneration;

#[derive(Props, Clone, PartialEq)]
pub struct RegenerationRateView {
    pub value: ManaRegeneration,
}

impl Layer for RegenerationRateView {
    type Layer = PresentationLayer;
}

impl View for RegenerationRateView {}
