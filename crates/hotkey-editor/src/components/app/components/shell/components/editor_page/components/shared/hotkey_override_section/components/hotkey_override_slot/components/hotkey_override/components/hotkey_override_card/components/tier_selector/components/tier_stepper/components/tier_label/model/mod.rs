use super::view::TierLabelView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct TierLabelModel {
    pub text: String,
}

impl From<&TierLabelView> for TierLabelModel {
    fn from(view: &TierLabelView) -> Self {
        let text = view.text.clone();
        Self { text }
    }
}

impl Layer for TierLabelModel {
    type Layer = PresentationLayer;
}

impl Model for TierLabelModel {
    type View = TierLabelView;
}
