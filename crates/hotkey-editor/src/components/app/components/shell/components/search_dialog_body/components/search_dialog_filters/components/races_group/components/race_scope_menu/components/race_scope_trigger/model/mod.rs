use super::view::RaceScopeTriggerView;
use dioxus::prelude::{EventHandler, MouseEvent, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct RaceScopeTriggerModel {
    #[props(into)]
    pub summary: String,
    pub is_open: bool,
    pub onclick: EventHandler<MouseEvent>,
}

impl From<&RaceScopeTriggerView> for RaceScopeTriggerModel {
    fn from(view: &RaceScopeTriggerView) -> Self {
        let RaceScopeTriggerView {
            summary,
            is_open,
            onclick,
        } = view.clone();
        Self {
            summary,
            is_open,
            onclick,
        }
    }
}

impl Layer for RaceScopeTriggerModel {
    type Layer = PresentationLayer;
}

impl Model for RaceScopeTriggerModel {
    type View = RaceScopeTriggerView;
}
