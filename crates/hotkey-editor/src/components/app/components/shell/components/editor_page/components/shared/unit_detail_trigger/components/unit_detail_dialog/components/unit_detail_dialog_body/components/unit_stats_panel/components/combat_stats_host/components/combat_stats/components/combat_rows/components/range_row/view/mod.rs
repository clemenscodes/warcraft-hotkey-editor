use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;
use warcraft_api::AttackRange;

#[derive(Clone, PartialEq)]
pub struct RangeRowView {
    pub value: AttackRange,
}

impl Layer for RangeRowView {
    type Layer = PresentationLayer;
}

impl View for RangeRowView {}
