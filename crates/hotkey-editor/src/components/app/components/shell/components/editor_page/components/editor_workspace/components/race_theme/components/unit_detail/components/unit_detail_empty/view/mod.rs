use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct UnitDetailEmptyView {
    pub message: String,
}

impl Layer for UnitDetailEmptyView {
    type Layer = PresentationLayer;
}

impl View for UnitDetailEmptyView {}
