use super::super::super::super::super::super::super::presentation::IslandAbilityData;
use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct AbilityRowView {
    pub(crate) own_ability: IslandAbilityData,
    pub(crate) shared_ability: IslandAbilityData,
}

impl Layer for AbilityRowView {
    type Layer = PresentationLayer;
}

impl View for AbilityRowView {}
