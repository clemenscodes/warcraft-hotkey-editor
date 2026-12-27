use super::view::PrimaryAttributeLabelView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct PrimaryAttributeLabelModel {
    #[props(into)]
    pub text: String,
}

impl From<&PrimaryAttributeLabelView> for PrimaryAttributeLabelModel {
    fn from(view: &PrimaryAttributeLabelView) -> Self {
        let PrimaryAttributeLabelView { text } = view.clone();
        Self { text }
    }
}

impl Layer for PrimaryAttributeLabelModel {
    type Layer = PresentationLayer;
}

impl Model for PrimaryAttributeLabelModel {
    type View = PrimaryAttributeLabelView;
}
