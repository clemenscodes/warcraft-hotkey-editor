use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;
use warcraft_api::DefenseType;

#[derive(Clone, PartialEq)]
pub struct DefenseTypeRowView {
    pub value: DefenseType,
}

impl Layer for DefenseTypeRowView {
    type Layer = PresentationLayer;
}

impl View for DefenseTypeRowView {}
