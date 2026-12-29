use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;
use hotkey_editor_application::identity::ObjectIdentity;

#[derive(Props, Clone, PartialEq)]
pub struct ObjectIdentityLabelView {
    pub unit_identity: ObjectIdentity,
}

impl Layer for ObjectIdentityLabelView {
    type Layer = PresentationLayer;
}

impl View for ObjectIdentityLabelView {}
