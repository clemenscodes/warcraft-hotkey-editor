use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct CarrierCardNameView {
    #[props(into)]
    pub text: String,
}

impl Layer for CarrierCardNameView {
    type Layer = PresentationLayer;
}

impl View for CarrierCardNameView {}
