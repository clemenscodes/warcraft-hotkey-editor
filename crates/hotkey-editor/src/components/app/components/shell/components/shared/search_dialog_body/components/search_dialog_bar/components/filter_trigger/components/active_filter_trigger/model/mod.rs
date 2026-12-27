use super::view::ActiveFilterTriggerView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct ActiveFilterTriggerModel {
    pub count: usize,
    pub onclick: EventHandler<MouseEvent>,
}

impl From<&ActiveFilterTriggerView> for ActiveFilterTriggerModel {
    fn from(view: &ActiveFilterTriggerView) -> Self {
        let ActiveFilterTriggerView { count, onclick } = view.clone();
        Self { count, onclick }
    }
}

impl Layer for ActiveFilterTriggerModel {
    type Layer = PresentationLayer;
}

impl Model for ActiveFilterTriggerModel {
    type View = ActiveFilterTriggerView;
}
