use super::view::UploadButtonInputView;
use dioxus::prelude::{EventHandler, FormEvent, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct UploadButtonInputModel {
    pub on_change: EventHandler<FormEvent>,
}

impl From<&UploadButtonInputView> for UploadButtonInputModel {
    fn from(view: &UploadButtonInputView) -> Self {
        let UploadButtonInputView { on_change } = view.clone();
        Self { on_change }
    }
}

impl Layer for UploadButtonInputModel {
    type Layer = PresentationLayer;
}

impl Model for UploadButtonInputModel {
    type View = UploadButtonInputView;
}
