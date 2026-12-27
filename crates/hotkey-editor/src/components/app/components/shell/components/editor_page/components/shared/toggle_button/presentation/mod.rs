use super::model::ToggleButtonModel;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::presentation::Presentation;

pub(super) struct ToggleButtonPresentation {
    pub(super) label: &'static str,
    pub(super) title: Option<&'static str>,
    pub(super) pressed: &'static str,
    pub(super) onclick: EventHandler<MouseEvent>,
    pub(super) onkeydown: EventHandler<KeyboardEvent>,
}

impl From<&ToggleButtonModel> for ToggleButtonPresentation {
    fn from(props: &ToggleButtonModel) -> Self {
        let label = props.label;
        let title = props.title;
        let pressed = match props.active {
            true => "true",
            false => "false",
        };
        let onclick = props.onclick;
        let onkeydown = props.onkeydown;
        Self {
            label,
            title,
            pressed,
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
