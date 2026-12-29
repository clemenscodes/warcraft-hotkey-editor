use crate::services::carriers::CarrierUnitView;
use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct CarriersGridView {
    pub carriers: Vec<CarrierUnitView>,
}

impl Layer for CarriersGridView {
    type Layer = PresentationLayer;
}

impl View for CarriersGridView {}
