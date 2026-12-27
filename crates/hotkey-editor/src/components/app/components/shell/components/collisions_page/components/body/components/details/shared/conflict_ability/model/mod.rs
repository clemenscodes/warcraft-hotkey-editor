use super::view::ConflictAbilityView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;
use warcraft_api::WarcraftObjectId;

#[derive(Props, Clone, PartialEq)]
pub struct ConflictAbilityModel {
    #[props(into)]
    pub ability_name: String,
    pub ability_id: WarcraftObjectId,
    pub icon_url: Option<String>,
    pub unit_id: WarcraftObjectId,
}

impl From<&ConflictAbilityView> for ConflictAbilityModel {
    fn from(view: &ConflictAbilityView) -> Self {
        let ConflictAbilityView {
            ability_name,
            ability_id,
            icon_url,
            unit_id,
        } = view.clone();
        Self {
            ability_name,
            ability_id,
            icon_url,
            unit_id,
        }
    }
}

impl Layer for ConflictAbilityModel {
    type Layer = PresentationLayer;
}

impl Model for ConflictAbilityModel {
    type View = ConflictAbilityView;
}
