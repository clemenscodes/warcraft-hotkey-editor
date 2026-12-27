use super::view::CarrierCardNameView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;
#[derive(Props, Clone, PartialEq)]
pub struct CarrierCardNameModel {
    #[props(into)]
    pub text: String,
}

impl From<&CarrierCardNameView> for CarrierCardNameModel {
    fn from(view: &CarrierCardNameView) -> Self {
        let CarrierCardNameView { text } = view.clone();
        Self { text }
    }
}

impl Layer for CarrierCardNameModel {
    type Layer = PresentationLayer;
}

impl Model for CarrierCardNameModel {
    type View = CarrierCardNameView;
}
