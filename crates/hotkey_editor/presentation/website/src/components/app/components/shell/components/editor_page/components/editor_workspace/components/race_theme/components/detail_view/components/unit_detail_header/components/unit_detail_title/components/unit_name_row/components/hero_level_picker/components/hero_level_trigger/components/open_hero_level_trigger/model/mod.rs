use super::view::OpenHeroLevelTriggerView;
use dioxus::prelude::{EventHandler, MouseEvent};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct OpenHeroLevelTriggerModel {
    pub text: String,
    pub click_handler: EventHandler<MouseEvent>,
}

impl From<&OpenHeroLevelTriggerView> for OpenHeroLevelTriggerModel {
    fn from(view: &OpenHeroLevelTriggerView) -> Self {
        let OpenHeroLevelTriggerView {
            text,
            click_handler,
        } = view.clone();
        Self {
            text,
            click_handler,
        }
    }
}

impl Layer for OpenHeroLevelTriggerModel {
    type Layer = PresentationLayer;
}

impl Model for OpenHeroLevelTriggerModel {
    type View = OpenHeroLevelTriggerView;
}
