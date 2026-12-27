use super::view::AltStateHeaderLabelColumnView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct AltStateHeaderLabelColumnModel {
    pub text: Option<String>,
}

impl From<&AltStateHeaderLabelColumnView> for AltStateHeaderLabelColumnModel {
    fn from(view: &AltStateHeaderLabelColumnView) -> Self {
        let AltStateHeaderLabelColumnView { text } = view.clone();
        Self { text }
    }
}

impl Layer for AltStateHeaderLabelColumnModel {
    type Layer = PresentationLayer;
}

impl Model for AltStateHeaderLabelColumnModel {
    type View = AltStateHeaderLabelColumnView;
}
