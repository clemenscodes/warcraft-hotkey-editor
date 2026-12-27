use super::super::super::super::super::super::super::presentation::IslandAbilityData;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct IslandConflictAbilityRowView {
    pub(crate) own_ability: IslandAbilityData,
    pub(crate) shared_ability: IslandAbilityData,
}

impl Layer for IslandConflictAbilityRowView {
    type Layer = PresentationLayer;
}

impl View for IslandConflictAbilityRowView {}
