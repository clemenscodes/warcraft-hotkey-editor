use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;
use warcraft_core_identity::ObjectIdentity;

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
