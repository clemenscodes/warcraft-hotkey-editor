use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;
use hotkey_editor_application::statistics::EffectiveHitPoints;

#[derive(Props, Clone, PartialEq)]
pub struct EffectiveHitPointsRowView {
    pub value: EffectiveHitPoints,
}

impl Layer for EffectiveHitPointsRowView {
    type Layer = PresentationLayer;
}

impl View for EffectiveHitPointsRowView {}
