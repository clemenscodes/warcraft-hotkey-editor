use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;
use hotkey_editor_application::statistics::regeneration::HitPointRegeneration;

#[derive(Props, Clone, PartialEq)]
pub struct RegenerationGainView {
    pub value: HitPointRegeneration,
}

impl Layer for RegenerationGainView {
    type Layer = PresentationLayer;
}

impl View for RegenerationGainView {}
