use crate::components::app::components::shell::components::race_tab_banner::components::tab_input::TabInputView;
use dioxus::prelude::{EventHandler, KeyboardEvent, MouseEvent};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct NightelfRaceTabModel {
    pub activity: bool,
    pub label: String,
    pub click_handler: EventHandler<MouseEvent>,
    pub key_press_handler: EventHandler<KeyboardEvent>,
}

impl From<&TabInputView> for NightelfRaceTabModel {
    fn from(view: &TabInputView) -> Self {
        let TabInputView {
            activity,
            label,
            click_handler,
            key_press_handler,
        } = view.clone();
        Self {
            activity,
            label,
            click_handler,
            key_press_handler,
        }
    }
}

impl Layer for NightelfRaceTabModel {
    type Layer = PresentationLayer;
}

impl Model for NightelfRaceTabModel {
    type View = TabInputView;
}
