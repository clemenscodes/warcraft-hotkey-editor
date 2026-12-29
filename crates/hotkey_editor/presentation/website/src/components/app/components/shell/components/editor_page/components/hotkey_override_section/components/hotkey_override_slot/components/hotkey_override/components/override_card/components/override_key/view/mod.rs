use dioxus::prelude::{EventHandler, Props};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct OverrideKeyView {
    #[props(into)]
    pub label: String,
    pub edit_state: bool,
    pub special_state: bool,
    #[props(into)]
    pub title: String,
    pub activate_handler: EventHandler<()>,
}

impl Layer for OverrideKeyView {
    type Layer = PresentationLayer;
}

impl View for OverrideKeyView {}
