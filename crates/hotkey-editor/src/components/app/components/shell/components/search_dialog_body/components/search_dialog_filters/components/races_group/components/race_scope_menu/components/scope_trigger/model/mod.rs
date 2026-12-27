use super::view::ScopeTriggerView;
use dioxus::prelude::{EventHandler, MouseEvent, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct ScopeTriggerModel {
    #[props(into)]
    pub summary: String,
    pub is_open: bool,
    pub onclick: EventHandler<MouseEvent>,
}

impl From<&ScopeTriggerView> for ScopeTriggerModel {
    fn from(view: &ScopeTriggerView) -> Self {
        let ScopeTriggerView {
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

impl Layer for ScopeTriggerModel {
    type Layer = PresentationLayer;
}

impl Model for ScopeTriggerModel {
    type View = ScopeTriggerView;
}
