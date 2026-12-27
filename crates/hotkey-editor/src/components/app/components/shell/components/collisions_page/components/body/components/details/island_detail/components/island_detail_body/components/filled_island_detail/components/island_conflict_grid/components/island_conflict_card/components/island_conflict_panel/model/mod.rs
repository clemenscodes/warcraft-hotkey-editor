use super::super::super::presentation::{IslandAbilityData, IslandUnitData};
use super::view::IslandConflictPanelView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct IslandConflictPanelModel {
    pub(crate) unit: IslandUnitData,
    pub(crate) own_ability: IslandAbilityData,
    pub(crate) shared_ability: IslandAbilityData,
}

impl From<&IslandConflictPanelView> for IslandConflictPanelModel {
    fn from(view: &IslandConflictPanelView) -> Self {
        let IslandConflictPanelView {
            unit,
            own_ability,
            shared_ability,
        } = view.clone();
        Self {
            unit,
            own_ability,
            shared_ability,
        }
    }
}

impl Layer for IslandConflictPanelModel {
    type Layer = PresentationLayer;
}

impl Model for IslandConflictPanelModel {
    type View = IslandConflictPanelView;
}
