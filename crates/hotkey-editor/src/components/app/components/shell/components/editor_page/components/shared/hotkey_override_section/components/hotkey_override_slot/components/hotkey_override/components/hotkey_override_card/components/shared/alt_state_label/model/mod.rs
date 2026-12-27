use super::view::AltStateLabelView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct AltStateLabelModel {
    pub text: Option<String>,
}

impl From<&AltStateLabelView> for AltStateLabelModel {
    fn from(view: &AltStateLabelView) -> Self {
        let AltStateLabelView { text } = view.clone();
        Self { text }
    }
}

impl Layer for AltStateLabelModel {
    type Layer = PresentationLayer;
}

impl Model for AltStateLabelModel {
    type View = AltStateLabelView;
}
