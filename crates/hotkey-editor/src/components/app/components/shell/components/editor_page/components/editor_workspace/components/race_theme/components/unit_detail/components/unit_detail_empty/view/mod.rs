use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct UnitDetailEmptyView {
    pub message: String,
}

impl Layer for UnitDetailEmptyView {
    type Layer = PresentationLayer;
}

impl View for UnitDetailEmptyView {}
