use crate::services::carriers::InspectedAbility;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;
use warcraft_core_identity::ObjectIdentity;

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
