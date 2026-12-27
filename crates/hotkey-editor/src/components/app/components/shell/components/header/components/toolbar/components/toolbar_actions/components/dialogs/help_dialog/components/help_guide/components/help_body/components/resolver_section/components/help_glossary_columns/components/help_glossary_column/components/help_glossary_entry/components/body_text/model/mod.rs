use super::view::BodyTextView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct BodyTextModel {
    #[props(into)]
    pub text: String,
}

impl From<&BodyTextView> for BodyTextModel {
    fn from(view: &BodyTextView) -> Self {
        let BodyTextView { text } = view.clone();
        Self { text }
    }
}

impl Layer for BodyTextModel {
    type Layer = PresentationLayer;
}

impl Model for BodyTextModel {
    type View = BodyTextView;
}
