use super::view::PreviewTextareaView;
use dioxus::prelude::ReadSignal;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct PreviewTextareaModel {
    pub text: ReadSignal<String>,
}

impl From<&PreviewTextareaView> for PreviewTextareaModel {
    fn from(view: &PreviewTextareaView) -> Self {
        let PreviewTextareaView { text } = view.clone();
        Self { text }
    }
}

impl Layer for PreviewTextareaModel {
    type Layer = PresentationLayer;
}

impl Model for PreviewTextareaModel {
    type View = PreviewTextareaView;
}
