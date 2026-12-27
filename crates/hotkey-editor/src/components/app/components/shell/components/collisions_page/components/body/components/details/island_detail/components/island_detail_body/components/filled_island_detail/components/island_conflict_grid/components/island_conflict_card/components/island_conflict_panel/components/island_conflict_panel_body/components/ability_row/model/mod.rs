use super::super::super::super::super::super::super::presentation::IslandAbilityData;
use super::view::AbilityRowView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct AbilityRowModel {
    pub(crate) own_ability: IslandAbilityData,
    pub(crate) shared_ability: IslandAbilityData,
}

impl From<&AbilityRowView> for AbilityRowModel {
    fn from(view: &AbilityRowView) -> Self {
        let AbilityRowView {
            own_ability,
            shared_ability,
        } = view.clone();
        Self {
            own_ability,
            shared_ability,
        }
    }
}

impl Layer for AbilityRowModel {
    type Layer = PresentationLayer;
}

impl Model for AbilityRowModel {
    type View = AbilityRowView;
}
