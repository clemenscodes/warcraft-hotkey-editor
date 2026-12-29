use super::model::ToggleButtonModel;
use dioxus::prelude::{EventHandler, KeyboardEvent, MouseEvent};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::presentation::Presentation;

pub(super) struct ToggleButtonPresentation {
    pub(super) label: &'static str,
    pub(super) title: Option<&'static str>,
    pub(super) press_label: &'static str,
    pub(super) click_handler: EventHandler<MouseEvent>,
    pub(super) key_press_handler: EventHandler<KeyboardEvent>,
}

impl From<&ToggleButtonModel> for ToggleButtonPresentation {
    fn from(props: &ToggleButtonModel) -> Self {
        let label = props.label;
        let title = props.title;
        let press_label = match props.activity {
            true => "true",
            false => "false",
        };
        let click_handler = props.click_handler;
        let key_press_handler = props.key_press_handler;
        Self {
            label,
            title,
            press_label,
            click_handler,
            key_press_handler,
        }
    }
}

impl Layer for ToggleButtonPresentation {
    type Layer = PresentationLayer;
}

impl Presentation for ToggleButtonPresentation {
    type Model = ToggleButtonModel;
}
