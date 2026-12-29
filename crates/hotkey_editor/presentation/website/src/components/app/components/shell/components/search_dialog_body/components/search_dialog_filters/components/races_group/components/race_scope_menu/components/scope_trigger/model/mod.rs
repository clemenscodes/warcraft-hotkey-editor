use super::view::ScopeTriggerView;
use dioxus::prelude::{EventHandler, MouseEvent};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct ScopeTriggerModel {
    pub summary: String,
    pub open_state: bool,
    pub click_handler: EventHandler<MouseEvent>,
}

impl From<&ScopeTriggerView> for ScopeTriggerModel {
    fn from(view: &ScopeTriggerView) -> Self {
        let ScopeTriggerView {
            summary,
            open_state,
            click_handler,
        } = view.clone();
        Self {
            summary,
            open_state,
            click_handler,
        }
    }
}

impl Layer for ScopeTriggerModel {
    type Layer = PresentationLayer;
}

impl Model for ScopeTriggerModel {
    type View = ScopeTriggerView;
}
