use crate::components::app::components::shell::components::shared::editable_keycap::EditableKeycapState;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct SpecialOverrideKeyView {
    pub label: String,
    pub state: EditableKeycapState,
    pub title: String,
    pub on_activate: EventHandler<()>,
}

impl Layer for SpecialOverrideKeyView {
    type Layer = PresentationLayer;
}

impl View for SpecialOverrideKeyView {}
