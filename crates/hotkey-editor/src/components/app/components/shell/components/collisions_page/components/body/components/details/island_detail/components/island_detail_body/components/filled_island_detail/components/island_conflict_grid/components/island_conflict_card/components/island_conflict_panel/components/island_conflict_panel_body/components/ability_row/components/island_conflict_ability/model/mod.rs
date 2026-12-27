use super::view::IslandConflictAbilityView;
use crate::services::carriers::InspectedAbility;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_core_identity::ObjectIdentity;

#[derive(Props, Clone, PartialEq)]
pub struct IslandConflictAbilityModel {
    #[props(into)]
    pub ability_name: String,
    pub ability_id: ObjectIdentity,
    pub icon_url: Option<String>,
    pub extra_count: usize,
    pub inspection: InspectedAbility,
}

impl From<&IslandConflictAbilityView> for IslandConflictAbilityModel {
    fn from(view: &IslandConflictAbilityView) -> Self {
        let IslandConflictAbilityView {
            ability_name,
            ability_id,
            icon_url,
            extra_count,
            inspection,
        } = view.clone();
        Self {
            ability_name,
            ability_id,
            icon_url,
            extra_count,
            inspection,
        }
    }
}

impl Layer for IslandConflictAbilityModel {
    type Layer = PresentationLayer;
}

impl Model for IslandConflictAbilityModel {
    type View = IslandConflictAbilityView;
}
