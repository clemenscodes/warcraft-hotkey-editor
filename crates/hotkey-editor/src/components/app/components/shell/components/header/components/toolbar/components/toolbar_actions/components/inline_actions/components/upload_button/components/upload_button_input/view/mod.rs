use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct UploadButtonInputView {
    pub on_change: EventHandler<FormEvent>,
}

impl Layer for UploadButtonInputView {
    type Layer = PresentationLayer;
}

impl View for UploadButtonInputView {}
