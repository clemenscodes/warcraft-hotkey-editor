use crate::services::carriers::InspectedAbility;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;
use warcraft_api::WarcraftObjectId;

#[derive(Clone, PartialEq)]
pub struct IslandConflictAbilityView {
    pub ability_name: String,
    pub ability_id: WarcraftObjectId,
    pub icon_url: Option<String>,
    pub extra_count: usize,
    pub inspection: InspectedAbility,
}

impl Layer for IslandConflictAbilityView {
    type Layer = PresentationLayer;
}

impl View for IslandConflictAbilityView {}
