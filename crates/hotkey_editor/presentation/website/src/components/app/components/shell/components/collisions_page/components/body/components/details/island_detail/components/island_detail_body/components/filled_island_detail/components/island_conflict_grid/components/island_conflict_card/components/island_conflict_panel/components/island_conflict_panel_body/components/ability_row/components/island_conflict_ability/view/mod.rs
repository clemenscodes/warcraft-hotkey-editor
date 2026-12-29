use crate::services::carriers::InspectedAbility;
use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;
use hotkey_editor_application::identity::ObjectIdentity;

#[derive(Props, Clone, PartialEq)]
pub struct IslandConflictAbilityView {
    #[props(into)]
    pub ability_name: String,
    pub ability_identity: ObjectIdentity,
    pub icon_address: Option<String>,
    pub extra_count: usize,
    pub inspection: InspectedAbility,
}

impl Layer for IslandConflictAbilityView {
    type Layer = PresentationLayer;
}

impl View for IslandConflictAbilityView {}
