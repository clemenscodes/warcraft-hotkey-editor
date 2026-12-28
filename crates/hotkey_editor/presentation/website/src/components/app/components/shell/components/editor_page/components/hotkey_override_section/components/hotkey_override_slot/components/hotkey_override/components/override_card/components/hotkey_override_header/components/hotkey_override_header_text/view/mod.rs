use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;
use warcraft_core_identity::ObjectIdentity;

#[derive(Props, Clone, PartialEq)]
pub struct HotkeyOverrideHeaderTextView {
    pub name_text: String,
    pub object_identity: ObjectIdentity,
}

impl Layer for HotkeyOverrideHeaderTextView {
    type Layer = PresentationLayer;
}

impl View for HotkeyOverrideHeaderTextView {}
