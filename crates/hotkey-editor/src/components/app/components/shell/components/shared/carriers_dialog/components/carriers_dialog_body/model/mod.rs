use super::view::CarriersDialogBodyView;
use crate::services::carriers::CarrierUnitView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct CarriersDialogBodyModel {
    pub carriers: Vec<CarrierUnitView>,
}

impl From<&CarriersDialogBodyView> for CarriersDialogBodyModel {
    fn from(view: &CarriersDialogBodyView) -> Self {
        let CarriersDialogBodyView { carriers } = view.clone();
        Self { carriers }
    }
}

impl Layer for CarriersDialogBodyModel {
    type Layer = PresentationLayer;
}

impl Model for CarriersDialogBodyModel {
    type View = CarriersDialogBodyView;
}

impl ddd::Layered for CarriersDialogBodyModel {
    type Layer = ddd::PresentationLayer;
}

impl ddd::Model for CarriersDialogBodyModel {
    type View = CarriersDialogBodyView;
}
