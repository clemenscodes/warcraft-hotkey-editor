use super::view::SwitchLabelView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct SwitchLabelModel {
    pub text: &'static str,
    pub popover_text: &'static str,
}

impl From<&SwitchLabelView> for SwitchLabelModel {
    fn from(view: &SwitchLabelView) -> Self {
        let SwitchLabelView { text, popover_text } = view.clone();
        Self { text, popover_text }
    }
}

impl Layer for SwitchLabelModel {
    type Layer = PresentationLayer;
}

impl Model for SwitchLabelModel {
    type View = SwitchLabelView;
}
