use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;
use hotkey_editor_application::identity::ObjectIdentity;

#[derive(Props, Clone, PartialEq)]
pub struct RivalAbilityView {
    #[props(into)]
    pub ability_name: String,
    pub ability_identity: ObjectIdentity,
    pub icon_address: Option<String>,
    pub unit_identity: ObjectIdentity,
}

impl Layer for RivalAbilityView {
    type Layer = PresentationLayer;
}

impl View for RivalAbilityView {}
