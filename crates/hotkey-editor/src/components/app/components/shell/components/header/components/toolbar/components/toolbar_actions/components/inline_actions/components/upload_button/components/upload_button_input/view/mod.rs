use dioxus::prelude::{EventHandler, FormEvent};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct UploadButtonInputView {
    pub on_change: EventHandler<FormEvent>,
}

impl Layer for UploadButtonInputView {
    type Layer = PresentationLayer;
}

impl View for UploadButtonInputView {}
