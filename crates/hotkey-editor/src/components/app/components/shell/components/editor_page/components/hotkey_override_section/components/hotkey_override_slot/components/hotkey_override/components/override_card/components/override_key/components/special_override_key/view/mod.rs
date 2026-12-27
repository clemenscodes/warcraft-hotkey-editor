use crate::components::app::components::shell::components::editable_keycap::EditableKeycapState;
use dioxus::prelude::EventHandler;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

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
