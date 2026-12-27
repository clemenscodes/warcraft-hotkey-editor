use super::view::IdleFilterTriggerView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct IdleFilterTriggerModel {
    pub count: usize,
    pub onclick: EventHandler<MouseEvent>,
}

impl From<&IdleFilterTriggerView> for IdleFilterTriggerModel {
    fn from(view: &IdleFilterTriggerView) -> Self {
        let IdleFilterTriggerView { count, onclick } = view.clone();
        Self { count, onclick }
    }
}

impl Layer for IdleFilterTriggerModel {
    type Layer = PresentationLayer;
}

impl Model for IdleFilterTriggerModel {
    type View = IdleFilterTriggerView;
}
