use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct DialogHeaderView {
    pub title: String,
    pub on_close: EventHandler<()>,
}

impl Layer for DialogHeaderView {
    type Layer = PresentationLayer;
}

impl View for DialogHeaderView {}
