use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;
use hotkey_editor_application::identity::ObjectIdentity;

#[derive(Props, Clone, PartialEq)]
pub struct UnitDetailTriggerView {
    pub icon_address: Option<String>,
    pub unit_identity: ObjectIdentity,
}

impl Layer for UnitDetailTriggerView {
    type Layer = PresentationLayer;
}

impl View for UnitDetailTriggerView {}
