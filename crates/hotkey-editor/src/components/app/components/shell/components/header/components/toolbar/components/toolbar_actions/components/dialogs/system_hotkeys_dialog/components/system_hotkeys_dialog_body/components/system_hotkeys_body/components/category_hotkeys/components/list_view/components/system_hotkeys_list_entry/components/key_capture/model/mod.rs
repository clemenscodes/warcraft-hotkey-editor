use super::view::KeyCaptureView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_core_identity::ObjectIdentity;

#[derive(Props, Clone, PartialEq)]
pub struct KeyCaptureModel {
    pub section_id: ObjectIdentity,
}

impl From<&KeyCaptureView> for KeyCaptureModel {
    fn from(view: &KeyCaptureView) -> Self {
        let KeyCaptureView { section_id } = view.clone();
        Self { section_id }
    }
}

impl Layer for KeyCaptureModel {
    type Layer = PresentationLayer;
}

impl Model for KeyCaptureModel {
    type View = KeyCaptureView;
}
