use super::view::ToggleButtonView;
use dioxus::prelude::{EventHandler, KeyboardEvent, MouseEvent};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct ToggleButtonModel {
    pub label: &'static str,
    pub activity: bool,
    pub title: Option<&'static str>,
    pub click_handler: EventHandler<MouseEvent>,
    pub key_press_handler: EventHandler<KeyboardEvent>,
}

impl From<&ToggleButtonView> for ToggleButtonModel {
    fn from(view: &ToggleButtonView) -> Self {
        let ToggleButtonView {
            label,
            activity,
            title,
            click_handler,
            key_press_handler,
        } = view.clone();
        Self {
            label,
            activity,
            title,
            click_handler,
            key_press_handler,
        }
    }
}

impl Layer for ToggleButtonModel {
    type Layer = PresentationLayer;
}

impl Model for ToggleButtonModel {
    type View = ToggleButtonView;
}
