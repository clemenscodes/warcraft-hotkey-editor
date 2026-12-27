use super::view::ConflictAbilityTriggerView;
use dioxus::prelude::{EventHandler, MouseEvent, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct ConflictAbilityTriggerModel {
    pub onclick: EventHandler<MouseEvent>,
    pub icon_src: Option<String>,
    #[props(into)]
    pub icon_alt: String,
}

impl From<&ConflictAbilityTriggerView> for ConflictAbilityTriggerModel {
    fn from(view: &ConflictAbilityTriggerView) -> Self {
        let ConflictAbilityTriggerView {
            onclick,
            icon_src,
            icon_alt,
        } = view.clone();
        Self {
            onclick,
            icon_src,
            icon_alt,
        }
    }
}

impl Layer for ConflictAbilityTriggerModel {
    type Layer = PresentationLayer;
}

impl Model for ConflictAbilityTriggerModel {
    type View = ConflictAbilityTriggerView;
}
