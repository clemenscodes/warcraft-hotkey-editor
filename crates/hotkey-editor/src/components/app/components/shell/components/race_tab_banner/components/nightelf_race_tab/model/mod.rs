use crate::components::app::components::shell::components::race_tab_banner::components::race_tab_input::RaceTabInputView;
use dioxus::prelude::{EventHandler, KeyboardEvent, MouseEvent, Props};
use domain_driven_design_core::model::Model;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::layer::Layer;

#[derive(Props, Clone, PartialEq)]
pub struct NightelfRaceTabModel {
    pub is_active: bool,
    pub label: String,
    pub onclick: EventHandler<MouseEvent>,
    pub onkeydown: EventHandler<KeyboardEvent>,
}

impl From<&RaceTabInputView> for NightelfRaceTabModel {
    fn from(view: &RaceTabInputView) -> Self {
        let RaceTabInputView {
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

impl Layer for NightelfRaceTabModel {
    type Layer = PresentationLayer;
}

impl Model for NightelfRaceTabModel {
    type View = RaceTabInputView;
}
