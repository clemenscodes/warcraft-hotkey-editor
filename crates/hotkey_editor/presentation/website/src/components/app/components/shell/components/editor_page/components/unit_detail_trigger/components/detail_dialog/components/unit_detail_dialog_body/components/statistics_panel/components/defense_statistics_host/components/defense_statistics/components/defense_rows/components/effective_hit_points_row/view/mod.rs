use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;
use warcraft_core_statistics::EffectiveHitPoints;

#[derive(Props, Clone, PartialEq)]
pub struct EffectiveHitPointsRowView {
    pub value: EffectiveHitPoints,
}

impl Layer for EffectiveHitPointsRowView {
    type Layer = PresentationLayer;
}

impl View for EffectiveHitPointsRowView {}
