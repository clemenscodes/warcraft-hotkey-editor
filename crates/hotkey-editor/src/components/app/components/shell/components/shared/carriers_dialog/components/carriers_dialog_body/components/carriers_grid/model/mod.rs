use super::view::CarriersGridView;
use crate::services::carriers::CarrierUnitView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct CarriersGridModel {
    pub carriers: Vec<CarrierUnitView>,
}

impl From<&CarriersGridView> for CarriersGridModel {
    fn from(view: &CarriersGridView) -> Self {
        let CarriersGridView { carriers } = view.clone();
        Self { carriers }
    }
}

impl Layer for CarriersGridModel {
    type Layer = PresentationLayer;
}

impl Model for CarriersGridModel {
    type View = CarriersGridView;
}
