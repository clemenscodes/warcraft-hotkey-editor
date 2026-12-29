use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;
use hotkey_editor_application::identity::ObjectIdentity;

#[derive(Props, Clone, PartialEq)]
pub struct MetadataLineView {
    pub name: String,
    pub unit_identity: ObjectIdentity,
    pub count: usize,
}

impl Layer for MetadataLineView {
    type Layer = PresentationLayer;
}

impl View for MetadataLineView {}
