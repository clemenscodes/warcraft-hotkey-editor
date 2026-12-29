use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;
use hotkey_editor_application::statistics::HitPoints;
use hotkey_editor_application::statistics::regeneration::HitPointRegeneration;

#[derive(Props, Clone, PartialEq)]
pub struct HitPointsRowView {
    pub value: HitPoints,
    pub regeneration: HitPointRegeneration,
}

impl Layer for HitPointsRowView {
    type Layer = PresentationLayer;
}

impl View for HitPointsRowView {}
