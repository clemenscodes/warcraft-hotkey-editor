use super::view::DisclaimerTextView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct DisclaimerTextModel {
    pub text: &'static str,
}

impl From<&DisclaimerTextView> for DisclaimerTextModel {
    fn from(view: &DisclaimerTextView) -> Self {
        let DisclaimerTextView { text } = view.clone();
        Self { text }
    }
}

impl Layer for DisclaimerTextModel {
    type Layer = PresentationLayer;
}

impl Model for DisclaimerTextModel {
    type View = DisclaimerTextView;
}
