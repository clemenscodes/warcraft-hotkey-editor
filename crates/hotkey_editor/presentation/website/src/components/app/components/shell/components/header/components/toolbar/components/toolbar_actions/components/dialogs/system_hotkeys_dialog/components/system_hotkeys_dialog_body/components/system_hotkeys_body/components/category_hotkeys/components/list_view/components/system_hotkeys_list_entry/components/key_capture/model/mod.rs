use super::view::KeyCaptureView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
use hotkey_editor_application::identity::ObjectIdentity;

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
