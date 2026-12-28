use dioxus::prelude::{Props, ReadSignal, ReadableExt};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct PreviewTextareaView {
    pub text: ReadSignal<String>,
}

impl Layer for PreviewTextareaView {
    type Layer = PresentationLayer;
}

impl View for PreviewTextareaView {}
