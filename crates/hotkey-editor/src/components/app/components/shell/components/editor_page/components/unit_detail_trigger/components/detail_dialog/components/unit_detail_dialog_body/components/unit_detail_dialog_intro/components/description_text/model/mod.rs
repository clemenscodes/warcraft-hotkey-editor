use super::view::DescriptionTextView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct DescriptionTextModel {
    #[props(into)]
    pub text: String,
}

impl From<&DescriptionTextView> for DescriptionTextModel {
    fn from(view: &DescriptionTextView) -> Self {
        let DescriptionTextView { text } = view.clone();
        Self { text }
    }
}

impl Layer for DescriptionTextModel {
    type Layer = PresentationLayer;
}

impl Model for DescriptionTextModel {
    type View = DescriptionTextView;
}
