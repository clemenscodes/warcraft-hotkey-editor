use super::view::FilterTriggerView;
use dioxus::prelude::{EventHandler, MouseEvent, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct FilterTriggerModel {
    pub active: bool,
    pub count: usize,
    pub onclick: EventHandler<MouseEvent>,
}

impl From<&FilterTriggerView> for FilterTriggerModel {
    fn from(view: &FilterTriggerView) -> Self {
        let FilterTriggerView {
            active,
            count,
            onclick,
        } = view.clone();
        Self {
            active,
            count,
            onclick,
        }
    }
}

impl Layer for FilterTriggerModel {
    type Layer = PresentationLayer;
}

impl Model for FilterTriggerModel {
    type View = FilterTriggerView;
}
