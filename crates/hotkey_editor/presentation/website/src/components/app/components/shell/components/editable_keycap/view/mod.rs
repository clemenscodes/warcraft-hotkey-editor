use super::state::EditableKeycapState;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct EditableKeycapView {
    #[props(into)]
    pub label: String,
    #[props(default)]
    pub state: EditableKeycapState,
}

impl Layer for EditableKeycapView {
    type Layer = PresentationLayer;
}

impl View for EditableKeycapView {}
