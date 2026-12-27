use super::view::CarrierCardView;
use crate::services::carriers::CarrierUnitView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct CarrierCardModel {
    pub carrier: CarrierUnitView,
}

impl From<&CarrierCardView> for CarrierCardModel {
    fn from(view: &CarrierCardView) -> Self {
        let CarrierCardView { carrier } = view.clone();
        Self { carrier }
    }
}

impl Layer for CarrierCardModel {
    type Layer = PresentationLayer;
}

impl Model for CarrierCardModel {
    type View = CarrierCardView;
}
