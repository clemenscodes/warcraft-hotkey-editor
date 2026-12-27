use super::view::SystemSlotLabelView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct SystemSlotLabelModel {
    #[props(into)]
    pub text: String,
}

impl From<&SystemSlotLabelView> for SystemSlotLabelModel {
    fn from(view: &SystemSlotLabelView) -> Self {
        let SystemSlotLabelView { text } = view.clone();
        Self { text }
    }
}

impl Layer for SystemSlotLabelModel {
    type Layer = PresentationLayer;
}

impl Model for SystemSlotLabelModel {
    type View = SystemSlotLabelView;
}
