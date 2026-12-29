use crate::components::app::components::shell::components::editable_keycap::EditableKeycapState;
use dioxus::prelude::{EventHandler, Props};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct SpecialOverrideKeyView {
    #[props(into)]
    pub label: String,
    pub state: EditableKeycapState,
    #[props(into)]
    pub title: String,
    pub activate_handler: EventHandler<()>,
}

impl Layer for SpecialOverrideKeyView {
    type Layer = PresentationLayer;
}

impl View for SpecialOverrideKeyView {}
