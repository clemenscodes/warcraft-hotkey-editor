use super::view::ToggleButtonView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct ToggleButtonModel {
    pub label: &'static str,
    pub active: bool,
    #[props(default)]
    pub title: Option<&'static str>,
    pub onclick: EventHandler<MouseEvent>,
    #[props(default)]
    pub onkeydown: EventHandler<KeyboardEvent>,
}

impl From<&ToggleButtonView> for ToggleButtonModel {
    fn from(view: &ToggleButtonView) -> Self {
        let ToggleButtonView {
            label,
            active,
            title,
            onclick,
            onkeydown,
        } = view.clone();
        Self {
            label,
            active,
            title,
            onclick,
            onkeydown,
        }
    }
}

impl Layer for ToggleButtonModel {
    type Layer = PresentationLayer;
}

impl Model for ToggleButtonModel {
    type View = ToggleButtonView;
}
