use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;
use hotkey_editor_application::identity::ObjectIdentity;

#[derive(Props, Clone, PartialEq)]
pub struct ConflictObjectIdentityView {
    pub object_identity: ObjectIdentity,
}

impl Layer for ConflictObjectIdentityView {
    type Layer = PresentationLayer;
}

impl View for ConflictObjectIdentityView {}
