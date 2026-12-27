use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct DialogCloseHostView {
    pub onclick: EventHandler<MouseEvent>,
}

impl Layer for DialogCloseHostView {
    type Layer = PresentationLayer;
}

impl View for DialogCloseHostView {}
