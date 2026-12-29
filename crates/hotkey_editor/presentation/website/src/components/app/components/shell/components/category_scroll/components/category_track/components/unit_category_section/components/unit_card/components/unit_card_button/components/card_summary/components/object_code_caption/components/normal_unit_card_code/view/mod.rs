use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;
use hotkey_editor_application::identity::ObjectIdentity;

#[derive(Props, Clone, PartialEq)]
pub struct NormalUnitCardIdentityView {
    pub unit_identity: ObjectIdentity,
}

impl Layer for NormalUnitCardIdentityView {
    type Layer = PresentationLayer;
}

impl View for NormalUnitCardIdentityView {}
