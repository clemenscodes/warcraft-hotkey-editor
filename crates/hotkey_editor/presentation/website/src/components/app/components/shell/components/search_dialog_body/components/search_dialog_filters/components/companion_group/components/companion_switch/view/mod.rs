use dioxus::prelude::{EventHandler, MouseEvent, Props};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct CompanionSwitchView {
    pub label: &'static str,
    pub popover_text: &'static str,
    pub switch_state: bool,
    pub click_handler: EventHandler<MouseEvent>,
}

impl Layer for CompanionSwitchView {
    type Layer = PresentationLayer;
}

impl View for CompanionSwitchView {}
