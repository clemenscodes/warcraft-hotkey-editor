use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;
use warcraft_core_statistics::DamageRate;

#[derive(Clone, PartialEq)]
pub struct DamagePerSecondRowView {
    pub value: Option<DamageRate>,
}

impl Layer for DamagePerSecondRowView {
    type Layer = PresentationLayer;
}

impl View for DamagePerSecondRowView {}
