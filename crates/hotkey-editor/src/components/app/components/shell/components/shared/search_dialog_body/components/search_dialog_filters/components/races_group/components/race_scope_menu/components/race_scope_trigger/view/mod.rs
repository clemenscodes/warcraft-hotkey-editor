use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct RaceScopeTriggerView {
    pub summary: String,
    pub is_open: bool,
    pub onclick: EventHandler<MouseEvent>,
}

impl Layer for RaceScopeTriggerView {
    type Layer = PresentationLayer;
}

impl View for RaceScopeTriggerView {}
