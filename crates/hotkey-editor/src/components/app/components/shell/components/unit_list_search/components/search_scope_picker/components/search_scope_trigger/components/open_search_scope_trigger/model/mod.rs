use super::view::OpenSearchScopeTriggerView;
use dioxus::prelude::{EventHandler, MouseEvent, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct OpenSearchScopeTriggerModel {
    #[props(into)]
    pub label: String,
    pub onclick: EventHandler<MouseEvent>,
}

impl From<&OpenSearchScopeTriggerView> for OpenSearchScopeTriggerModel {
    fn from(view: &OpenSearchScopeTriggerView) -> Self {
        let OpenSearchScopeTriggerView { label, onclick } = view.clone();
        Self { label, onclick }
    }
}

impl Layer for OpenSearchScopeTriggerModel {
    type Layer = PresentationLayer;
}

impl Model for OpenSearchScopeTriggerModel {
    type View = OpenSearchScopeTriggerView;
}
