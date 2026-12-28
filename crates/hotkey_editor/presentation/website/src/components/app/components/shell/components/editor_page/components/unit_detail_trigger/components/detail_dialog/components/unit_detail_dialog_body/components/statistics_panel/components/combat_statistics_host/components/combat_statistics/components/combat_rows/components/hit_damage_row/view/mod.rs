use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;
use warcraft_core_statistics::DamageRange;

#[derive(Props, Clone, PartialEq)]
pub struct HitDamageRowView {
    pub value: DamageRange,
}

impl Layer for HitDamageRowView {
    type Layer = PresentationLayer;
}

impl View for HitDamageRowView {}
