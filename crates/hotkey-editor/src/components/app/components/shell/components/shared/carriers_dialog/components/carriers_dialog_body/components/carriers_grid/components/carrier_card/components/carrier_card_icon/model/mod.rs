use super::view::CarrierCardIconView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;
#[derive(Props, Clone, PartialEq)]
pub struct CarrierCardIconModel {
    pub src: Option<String>,
    #[props(into)]
    pub alt: String,
}

impl From<&CarrierCardIconView> for CarrierCardIconModel {
    fn from(view: &CarrierCardIconView) -> Self {
        let CarrierCardIconView { src, alt } = view.clone();
        Self { src, alt }
    }
}

impl Layer for CarrierCardIconModel {
    type Layer = PresentationLayer;
}

impl Model for CarrierCardIconModel {
    type View = CarrierCardIconView;
}
