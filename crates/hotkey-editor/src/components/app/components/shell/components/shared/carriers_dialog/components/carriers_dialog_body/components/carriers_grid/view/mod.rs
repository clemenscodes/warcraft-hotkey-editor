use crate::services::carriers::CarrierUnitView;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct CarriersGridView {
    pub carriers: Vec<CarrierUnitView>,
}

impl Layer for CarriersGridView {
    type Layer = PresentationLayer;
}

impl View for CarriersGridView {}
