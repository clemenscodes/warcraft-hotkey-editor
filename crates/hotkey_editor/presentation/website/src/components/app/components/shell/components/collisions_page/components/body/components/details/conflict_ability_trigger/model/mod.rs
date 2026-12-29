use super::view::ConflictAbilityTriggerView;
use dioxus::prelude::{EventHandler, MouseEvent};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct ConflictAbilityTriggerModel {
    pub click_handler: EventHandler<MouseEvent>,
    pub icon_source: Option<String>,
    pub icon_alternative: String,
}

impl From<&ConflictAbilityTriggerView> for ConflictAbilityTriggerModel {
    fn from(view: &ConflictAbilityTriggerView) -> Self {
        let ConflictAbilityTriggerView {
            click_handler,
            icon_source,
            icon_alternative,
        } = view.clone();
        Self {
            click_handler,
            icon_source,
            icon_alternative,
        }
    }
}

impl Layer for ConflictAbilityTriggerModel {
    type Layer = PresentationLayer;
}

impl Model for ConflictAbilityTriggerModel {
    type View = ConflictAbilityTriggerView;
}
