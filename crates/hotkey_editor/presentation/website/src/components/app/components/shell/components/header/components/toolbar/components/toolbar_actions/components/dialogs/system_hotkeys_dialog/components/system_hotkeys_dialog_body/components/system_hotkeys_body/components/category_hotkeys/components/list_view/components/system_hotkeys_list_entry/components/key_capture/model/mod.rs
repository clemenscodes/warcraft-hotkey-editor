use super::view::KeyCaptureView;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_core_identity::ObjectIdentity;

#[derive(Clone, PartialEq)]
pub struct KeyCaptureModel {
    pub section_identity: ObjectIdentity,
}

impl From<&KeyCaptureView> for KeyCaptureModel {
    fn from(view: &KeyCaptureView) -> Self {
        let KeyCaptureView { section_identity } = view.clone();
        Self { section_identity }
    }
}

impl Layer for KeyCaptureModel {
    type Layer = PresentationLayer;
}

impl Model for KeyCaptureModel {
    type View = KeyCaptureView;
}
