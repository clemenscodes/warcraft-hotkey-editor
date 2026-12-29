use super::view::ClosedHeroLevelTriggerView;
use dioxus::prelude::{EventHandler, MouseEvent};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct ClosedHeroLevelTriggerModel {
    pub text: String,
    pub click_handler: EventHandler<MouseEvent>,
}

impl From<&ClosedHeroLevelTriggerView> for ClosedHeroLevelTriggerModel {
    fn from(view: &ClosedHeroLevelTriggerView) -> Self {
        let ClosedHeroLevelTriggerView {
            text,
            click_handler,
        } = view.clone();
        Self {
            text,
            click_handler,
        }
    }
}

impl Layer for ClosedHeroLevelTriggerModel {
    type Layer = PresentationLayer;
}

impl Model for ClosedHeroLevelTriggerModel {
    type View = ClosedHeroLevelTriggerView;
}
