use super::view::SearchScopeTriggerView;
use dioxus::prelude::{EventHandler, MouseEvent, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct SearchScopeTriggerModel {
    #[props(into)]
    pub label: String,
    pub is_open: bool,
    pub onclick: EventHandler<MouseEvent>,
}

impl From<&SearchScopeTriggerView> for SearchScopeTriggerModel {
    fn from(view: &SearchScopeTriggerView) -> Self {
        let SearchScopeTriggerView {
            label,
            is_open,
            onclick,
        } = view.clone();
        Self {
            label,
            is_open,
            onclick,
        }
    }
}

impl Layer for SearchScopeTriggerModel {
    type Layer = PresentationLayer;
}

impl Model for SearchScopeTriggerModel {
    type View = SearchScopeTriggerView;
}
