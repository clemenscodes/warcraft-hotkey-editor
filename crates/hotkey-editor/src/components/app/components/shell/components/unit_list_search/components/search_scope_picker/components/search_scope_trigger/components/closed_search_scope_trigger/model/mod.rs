use super::view::ClosedSearchScopeTriggerView;
use dioxus::prelude::{EventHandler, MouseEvent, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct ClosedSearchScopeTriggerModel {
    #[props(into)]
    pub label: String,
    pub onclick: EventHandler<MouseEvent>,
}

impl From<&ClosedSearchScopeTriggerView> for ClosedSearchScopeTriggerModel {
    fn from(view: &ClosedSearchScopeTriggerView) -> Self {
        let ClosedSearchScopeTriggerView { label, onclick } = view.clone();
        Self { label, onclick }
    }
}

impl Layer for ClosedSearchScopeTriggerModel {
    type Layer = PresentationLayer;
}

impl Model for ClosedSearchScopeTriggerModel {
    type View = ClosedSearchScopeTriggerView;
}
