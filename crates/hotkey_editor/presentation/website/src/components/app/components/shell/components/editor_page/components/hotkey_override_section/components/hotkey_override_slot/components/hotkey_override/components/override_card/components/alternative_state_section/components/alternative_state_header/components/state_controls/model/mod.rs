use super::view::StateControlsView;
use dioxus::prelude::EventHandler;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct StateControlsModel {
    pub hotkey_label: String,
    pub edit_state: bool,
    pub special_state: bool,
    pub position_click_handler: EventHandler<()>,
    pub hotkey_activate_handler: EventHandler<()>,
}

impl From<&StateControlsView> for StateControlsModel {
    fn from(view: &StateControlsView) -> Self {
        let StateControlsView {
            hotkey_label,
            edit_state,
            special_state,
            position_click_handler,
            hotkey_activate_handler,
        } = view.clone();
        Self {
            hotkey_label,
            edit_state,
            special_state,
            position_click_handler,
            hotkey_activate_handler,
        }
    }
}

impl Layer for StateControlsModel {
    type Layer = PresentationLayer;
}

impl Model for StateControlsModel {
    type View = StateControlsView;
}
