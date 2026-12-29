use dioxus::prelude::{EventHandler, KeyboardEvent, MouseEvent, Props};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct ToggleButtonView {
    pub label: &'static str,
    pub activity: bool,
    #[props(default)]
    pub title: Option<&'static str>,
    pub click_handler: EventHandler<MouseEvent>,
    #[props(default)]
    pub key_press_handler: EventHandler<KeyboardEvent>,
}

impl Layer for ToggleButtonView {
    type Layer = PresentationLayer;
}

impl View for ToggleButtonView {}
