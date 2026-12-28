use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;
use warcraft_core_statistics::DamageRate;

#[derive(Props, Clone, PartialEq)]
pub struct DamageRateRowView {
    pub value: Option<DamageRate>,
}

impl Layer for DamageRateRowView {
    type Layer = PresentationLayer;
}

impl View for DamageRateRowView {}
