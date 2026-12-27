use super::super::super::super::super::super::super::presentation::IslandAbilityData;
use super::view::IslandConflictAbilityRowView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct IslandConflictAbilityRowModel {
    pub(crate) own_ability: IslandAbilityData,
    pub(crate) shared_ability: IslandAbilityData,
}

impl From<&IslandConflictAbilityRowView> for IslandConflictAbilityRowModel {
    fn from(view: &IslandConflictAbilityRowView) -> Self {
        let IslandConflictAbilityRowView {
            own_ability,
            shared_ability,
        } = view.clone();
        Self {
            own_ability,
            shared_ability,
        }
    }
}

impl Layer for IslandConflictAbilityRowModel {
    type Layer = PresentationLayer;
}

impl Model for IslandConflictAbilityRowModel {
    type View = IslandConflictAbilityRowView;
}
