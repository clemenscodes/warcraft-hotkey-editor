use super::view::HelpBodyTextView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct HelpBodyTextModel {
    #[props(into)]
    pub text: String,
}

impl From<&HelpBodyTextView> for HelpBodyTextModel {
    fn from(view: &HelpBodyTextView) -> Self {
        let HelpBodyTextView { text } = view.clone();
        Self { text }
    }
}

impl Layer for HelpBodyTextModel {
    type Layer = PresentationLayer;
}

impl Model for HelpBodyTextModel {
    type View = HelpBodyTextView;
}
