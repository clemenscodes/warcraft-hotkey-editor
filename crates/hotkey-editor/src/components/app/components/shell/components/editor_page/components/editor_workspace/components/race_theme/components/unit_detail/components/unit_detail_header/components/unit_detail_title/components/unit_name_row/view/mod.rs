use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct UnitNameRowView {
    pub unit_name: &'static str,
    pub has_hero_attributes: bool,
}

impl Layer for UnitNameRowView {
    type Layer = PresentationLayer;
}

impl View for UnitNameRowView {}
