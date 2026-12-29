use crate::services::carriers::CarrierUnitView;
use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct CarrierCardView {
    pub carrier: CarrierUnitView,
}

impl Layer for CarrierCardView {
    type Layer = PresentationLayer;
}

impl View for CarrierCardView {}
