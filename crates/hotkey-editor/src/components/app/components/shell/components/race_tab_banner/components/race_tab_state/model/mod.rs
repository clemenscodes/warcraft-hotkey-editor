use crate::components::app::components::shell::components::race_tab_banner::components::tab_input::TabInputView;
use dioxus::prelude::{EventHandler, KeyboardEvent, MouseEvent, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct RaceTabStateModel {
    pub is_active: bool,
    pub label: String,
    pub onclick: EventHandler<MouseEvent>,
    pub onkeydown: EventHandler<KeyboardEvent>,
}

impl From<&TabInputView> for RaceTabStateModel {
    fn from(view: &TabInputView) -> Self {
        let TabInputView {
            is_active,
            label,
            onclick,
            onkeydown,
        } = view.clone();
        Self {
            is_active,
            label,
            onclick,
            onkeydown,
        }
    }
}

impl Layer for RaceTabStateModel {
    type Layer = PresentationLayer;
}

impl Model for RaceTabStateModel {
    type View = TabInputView;
}
