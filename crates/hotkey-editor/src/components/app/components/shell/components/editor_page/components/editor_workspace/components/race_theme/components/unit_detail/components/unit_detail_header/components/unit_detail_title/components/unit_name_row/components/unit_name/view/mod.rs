use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct UnitNameView {
    pub text: &'static str,
}

impl Layer for UnitNameView {
    type Layer = PresentationLayer;
}

impl View for UnitNameView {}
