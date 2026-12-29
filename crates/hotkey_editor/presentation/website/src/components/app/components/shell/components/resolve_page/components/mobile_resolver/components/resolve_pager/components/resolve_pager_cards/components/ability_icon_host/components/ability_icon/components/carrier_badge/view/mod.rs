use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct CarrierBadgeView {
    pub count: usize,
    pub winner_state: bool,
}

impl Layer for CarrierBadgeView {
    type Layer = PresentationLayer;
}

impl View for CarrierBadgeView {}
