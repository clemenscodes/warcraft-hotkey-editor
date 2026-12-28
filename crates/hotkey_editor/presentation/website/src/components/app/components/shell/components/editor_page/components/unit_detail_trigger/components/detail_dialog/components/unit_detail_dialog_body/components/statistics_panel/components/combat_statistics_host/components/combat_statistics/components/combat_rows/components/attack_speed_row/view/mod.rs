use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;
use warcraft_core_statistics::AttackSpeed;

#[derive(Props, Clone, PartialEq)]
pub struct AttackSpeedRowView {
    pub value: AttackSpeed,
}

impl Layer for AttackSpeedRowView {
    type Layer = PresentationLayer;
}

impl View for AttackSpeedRowView {}
