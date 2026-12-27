use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct FilterSwitchView {
    pub is_on: bool,
    pub onclick: EventHandler<MouseEvent>,
}

impl Layer for FilterSwitchView {
    type Layer = PresentationLayer;
}

impl View for FilterSwitchView {}
