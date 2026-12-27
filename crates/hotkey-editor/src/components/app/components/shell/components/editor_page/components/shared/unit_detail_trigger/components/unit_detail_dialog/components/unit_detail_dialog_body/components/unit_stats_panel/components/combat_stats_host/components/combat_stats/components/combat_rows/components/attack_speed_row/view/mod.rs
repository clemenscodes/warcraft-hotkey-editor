use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;
use warcraft_api::AttackSpeed;

#[derive(Clone, PartialEq)]
pub struct AttackSpeedRowView {
    pub value: AttackSpeed,
}

impl Layer for AttackSpeedRowView {
    type Layer = PresentationLayer;
}

impl View for AttackSpeedRowView {}
