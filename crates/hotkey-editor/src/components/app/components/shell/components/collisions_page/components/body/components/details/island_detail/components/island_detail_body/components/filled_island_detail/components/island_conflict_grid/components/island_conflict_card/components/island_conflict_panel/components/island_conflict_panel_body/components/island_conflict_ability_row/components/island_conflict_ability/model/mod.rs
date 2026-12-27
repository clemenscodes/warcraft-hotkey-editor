use super::view::IslandConflictAbilityView;
use crate::services::carriers::InspectedAbility;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;
use warcraft_api::WarcraftObjectId;

#[derive(Props, Clone, PartialEq)]
pub struct IslandConflictAbilityModel {
    #[props(into)]
    pub ability_name: String,
    pub ability_id: WarcraftObjectId,
    pub icon_url: Option<String>,
    pub extra_count: usize,
    pub inspected: InspectedAbility,
}

impl From<&IslandConflictAbilityView> for IslandConflictAbilityModel {
    fn from(view: &IslandConflictAbilityView) -> Self {
        let IslandConflictAbilityView {
            ability_name,
            ability_id,
            icon_url,
            extra_count,
            inspected,
        } = view.clone();
        Self {
            ability_name,
            ability_id,
            icon_url,
            extra_count,
            inspected,
        }
    }
}

impl Layer for IslandConflictAbilityModel {
    type Layer = PresentationLayer;
}

impl Model for IslandConflictAbilityModel {
    type View = IslandConflictAbilityView;
}
