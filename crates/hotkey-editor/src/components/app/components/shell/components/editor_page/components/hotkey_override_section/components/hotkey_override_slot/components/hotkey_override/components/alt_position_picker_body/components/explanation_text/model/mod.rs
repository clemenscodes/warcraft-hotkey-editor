use super::view::ExplanationTextView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct ExplanationTextModel {
    #[props(into)]
    pub text: String,
}

impl From<&ExplanationTextView> for ExplanationTextModel {
    fn from(view: &ExplanationTextView) -> Self {
        let ExplanationTextView { text } = view.clone();
        Self { text }
    }
}

impl Layer for ExplanationTextModel {
    type Layer = PresentationLayer;
}

impl Model for ExplanationTextModel {
    type View = ExplanationTextView;
}
