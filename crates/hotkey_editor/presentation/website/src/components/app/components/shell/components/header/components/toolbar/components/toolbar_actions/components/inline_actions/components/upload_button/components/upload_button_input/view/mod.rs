use dioxus::prelude::{EventHandler, FormEvent, Props};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct UploadButtonInputView {
    pub change_handler: EventHandler<FormEvent>,
}

impl Layer for UploadButtonInputView {
    type Layer = PresentationLayer;
}

impl View for UploadButtonInputView {}
