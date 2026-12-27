use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct OverrideKeyView {
    pub label: String,
    pub is_editing: bool,
    pub is_special: bool,
    pub title: String,
    pub on_activate: EventHandler<()>,
}

impl Layer for OverrideKeyView {
    type Layer = PresentationLayer;
}

impl View for OverrideKeyView {}
