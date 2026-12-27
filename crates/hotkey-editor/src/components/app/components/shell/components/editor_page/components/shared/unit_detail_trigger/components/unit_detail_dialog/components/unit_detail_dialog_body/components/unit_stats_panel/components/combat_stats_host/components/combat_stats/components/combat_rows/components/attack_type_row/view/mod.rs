use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;
use warcraft_api::AttackType;

#[derive(Clone, PartialEq)]
pub struct AttackTypeRowView {
    pub value: AttackType,
}

impl Layer for AttackTypeRowView {
    type Layer = PresentationLayer;
}

impl View for AttackTypeRowView {}
