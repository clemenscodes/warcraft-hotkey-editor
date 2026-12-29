use dioxus::prelude::{EventHandler, MouseEvent, Props};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct ScopeTriggerView {
    #[props(into)]
    pub summary: String,
    pub open_state: bool,
    pub click_handler: EventHandler<MouseEvent>,
}

impl Layer for ScopeTriggerView {
    type Layer = PresentationLayer;
}

impl View for ScopeTriggerView {}
