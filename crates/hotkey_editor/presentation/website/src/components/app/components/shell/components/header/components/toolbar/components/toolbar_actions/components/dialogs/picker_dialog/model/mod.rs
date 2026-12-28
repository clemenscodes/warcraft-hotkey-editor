use super::view::PickerDialogView;
use dioxus::prelude::EventHandler;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use keybind_application::system_hotkey::KeyConflicts;
use warcraft_core_key::KeyCode;

#[derive(Clone, PartialEq)]
pub struct PickerDialogModel {
    pub title: String,
    pub current_code: KeyCode,
    pub conflicts: KeyConflicts,
    pub open_state: bool,
    pub pick_handler: EventHandler<KeyCode>,
    pub close_handler: EventHandler<()>,
}

impl From<&PickerDialogView> for PickerDialogModel {
    fn from(view: &PickerDialogView) -> Self {
        let PickerDialogView {
            title,
            current_code,
            conflicts,
            open_state,
            pick_handler,
            close_handler,
        } = view.clone();
        Self {
            title,
            current_code,
            conflicts,
            open_state,
            pick_handler,
            close_handler,
        }
    }
}

impl Layer for PickerDialogModel {
    type Layer = PresentationLayer;
}

impl Model for PickerDialogModel {
    type View = PickerDialogView;
}
