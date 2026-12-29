use super::view::HeroLevelTriggerView;
use dioxus::prelude::{EventHandler, MouseEvent};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct HeroLevelTriggerModel {
    pub text: String,
    pub open_state: bool,
    pub click_handler: EventHandler<MouseEvent>,
}

impl From<&HeroLevelTriggerView> for HeroLevelTriggerModel {
    fn from(view: &HeroLevelTriggerView) -> Self {
        let HeroLevelTriggerView {
            text,
            open_state,
            click_handler,
        } = view.clone();
        Self {
            text,
            open_state,
            click_handler,
        }
    }
}

impl Layer for HeroLevelTriggerModel {
    type Layer = PresentationLayer;
}

impl Model for HeroLevelTriggerModel {
    type View = HeroLevelTriggerView;
}
