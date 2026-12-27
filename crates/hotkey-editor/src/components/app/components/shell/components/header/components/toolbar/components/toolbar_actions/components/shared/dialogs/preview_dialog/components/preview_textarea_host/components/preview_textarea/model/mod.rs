use super::view::PreviewTextareaView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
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
