use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;
use warcraft_api::DamageRange;

#[derive(Clone, PartialEq)]
pub struct DamageRowView {
    pub value: DamageRange,
}

impl Layer for DamageRowView {
    type Layer = PresentationLayer;
}

impl View for DamageRowView {}
