use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;
use hotkey_editor_application::identity::ObjectIdentity;

#[derive(Props, Clone, PartialEq)]
pub struct ObjectIdentityCaptionView {
    pub unit_identity: ObjectIdentity,
    pub selection_state: bool,
}

impl Layer for ObjectIdentityCaptionView {
    type Layer = PresentationLayer;
}

impl View for ObjectIdentityCaptionView {}
