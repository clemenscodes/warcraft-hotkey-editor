use super::view::UploadButtonInputView;
use dioxus::prelude::{EventHandler, FormEvent};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct UploadButtonInputModel {
    pub change_handler: EventHandler<FormEvent>,
}

impl From<&UploadButtonInputView> for UploadButtonInputModel {
    fn from(view: &UploadButtonInputView) -> Self {
        let UploadButtonInputView { change_handler } = view.clone();
        Self { change_handler }
    }
}

impl Layer for UploadButtonInputModel {
    type Layer = PresentationLayer;
}

impl Model for UploadButtonInputModel {
    type View = UploadButtonInputView;
}
