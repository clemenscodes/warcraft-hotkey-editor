use super::view::StateControlsView;
use dioxus::prelude::{EventHandler, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct StateControlsModel {
    pub show: bool,
    pub hotkey_label: String,
    pub edit_state: bool,
    pub is_special: bool,
    pub on_position_click: EventHandler<()>,
    pub on_hotkey_activate: EventHandler<()>,
}

impl From<&StateControlsView> for StateControlsModel {
    fn from(view: &StateControlsView) -> Self {
        let StateControlsView {
            show,
            hotkey_label,
            edit_state,
            is_special,
            on_position_click,
            on_hotkey_activate,
        } = view.clone();
        Self {
            show,
            hotkey_label,
            edit_state,
            is_special,
            on_position_click,
            on_hotkey_activate,
        }
    }
}

impl Layer for StateControlsModel {
    type Layer = PresentationLayer;
}

impl Model for StateControlsModel {
    type View = StateControlsView;
}
