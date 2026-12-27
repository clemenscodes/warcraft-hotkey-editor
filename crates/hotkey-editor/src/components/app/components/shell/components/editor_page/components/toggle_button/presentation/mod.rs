use super::model::ToggleButtonModel;
use dioxus::prelude::{EventHandler, KeyboardEvent, MouseEvent};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::presentation::Presentation;

pub(super) struct ToggleButtonPresentation {
    pub(super) label: &'static str,
    pub(super) title: Option<&'static str>,
    pub(super) press_label: &'static str,
    pub(super) onclick: EventHandler<MouseEvent>,
    pub(super) onkeydown: EventHandler<KeyboardEvent>,
}

impl From<&ToggleButtonModel> for ToggleButtonPresentation {
    fn from(props: &ToggleButtonModel) -> Self {
        let label = props.label;
        let title = props.title;
        let press_label = match props.active {
            true => "true",
            false => "false",
        };
        let onclick = props.onclick;
        let onkeydown = props.onkeydown;
        Self {
            label,
            title,
            press_label,
            onclick,
            onkeydown,
        }
    }
}

impl Layer for ToggleButtonPresentation {
    type Layer = PresentationLayer;
}

impl Presentation for ToggleButtonPresentation {
    type Model = ToggleButtonModel;
}
