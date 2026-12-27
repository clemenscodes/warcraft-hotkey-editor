use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct HeroLevelTriggerView {
    pub number: String,
    pub is_open: bool,
    pub onclick: EventHandler<MouseEvent>,
}

impl Layer for HeroLevelTriggerView {
    type Layer = PresentationLayer;
}

impl View for HeroLevelTriggerView {}
