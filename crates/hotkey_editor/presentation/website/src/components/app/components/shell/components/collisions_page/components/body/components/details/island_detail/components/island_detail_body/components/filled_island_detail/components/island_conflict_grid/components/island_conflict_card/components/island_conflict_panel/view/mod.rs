use super::super::super::presentation::{IslandAbilityData, IslandUnitData};
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct IslandConflictPanelView {
    pub(crate) unit: IslandUnitData,
    pub(crate) own_ability: IslandAbilityData,
    pub(crate) shared_ability: IslandAbilityData,
}

impl Layer for IslandConflictPanelView {
    type Layer = PresentationLayer;
}

impl View for IslandConflictPanelView {}
