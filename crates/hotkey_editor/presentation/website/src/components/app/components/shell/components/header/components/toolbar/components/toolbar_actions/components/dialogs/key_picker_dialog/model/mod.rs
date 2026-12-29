use super::state::KeyPickerCell;
use super::view::KeyPickerDialogView;
use dioxus::prelude::EventHandler;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
use hotkey_editor_application::hotkey::HotkeyToken;

#[derive(Clone, PartialEq)]
pub struct KeyPickerDialogModel {
    pub title: String,
    pub rows: Vec<Vec<KeyPickerCell>>,
    pub open_state: bool,
    pub conflict_permission: bool,
    pub pick_handler: EventHandler<HotkeyToken>,
    pub close_handler: EventHandler<()>,
}

impl From<&KeyPickerDialogView> for KeyPickerDialogModel {
    fn from(view: &KeyPickerDialogView) -> Self {
        let KeyPickerDialogView {
            title,
            rows,
            open_state,
            conflict_permission,
            pick_handler,
            close_handler,
        } = view.clone();
        Self {
            title,
            rows,
            open_state,
            conflict_permission,
            pick_handler,
            close_handler,
        }
    }
}

impl Layer for KeyPickerDialogModel {
    type Layer = PresentationLayer;
}

impl Model for KeyPickerDialogModel {
    type View = KeyPickerDialogView;
}
