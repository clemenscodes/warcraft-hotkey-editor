use dioxus::prelude::{EventHandler, KeyboardEvent, MouseEvent, Props};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;
use hotkey_editor_application::race::Race;

#[derive(Props, Clone, PartialEq)]
pub struct RaceScopeBadgeView {
    pub race: Race,
    pub activity: bool,
    pub label: String,
    pub click_handler: EventHandler<MouseEvent>,
    pub key_press_handler: EventHandler<KeyboardEvent>,
}

impl Layer for RaceScopeBadgeView {
    type Layer = PresentationLayer;
}

impl View for RaceScopeBadgeView {}
