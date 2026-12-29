use super::view::HotkeyPickerDialogDialogView;
use dioxus::prelude::EventHandler;
use hotkey_editor_application::hotkey::HotkeyToken;

use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::dialogs::key_picker_dialog::KeyPickerCell;
use domain_driven_design_application::model::Model;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::layer::Layer;

#[derive(Clone, PartialEq)]
pub struct HotkeyPickerDialogDialogModel {
    pub visibility: bool,
    pub title: String,
    pub rows: Vec<Vec<KeyPickerCell>>,
    pub pick_handler: EventHandler<HotkeyToken>,
    pub close_handler: EventHandler<()>,
}

impl From<&HotkeyPickerDialogDialogView> for HotkeyPickerDialogDialogModel {
    fn from(view: &HotkeyPickerDialogDialogView) -> Self {
        let HotkeyPickerDialogDialogView {
            visibility,
            title,
            rows,
            pick_handler,
            close_handler,
        } = view.clone();
        Self {
            visibility,
            title,
            rows,
            pick_handler,
            close_handler,
        }
    }
}

impl Layer for HotkeyPickerDialogDialogModel {
    type Layer = PresentationLayer;
}

impl Model for HotkeyPickerDialogDialogModel {
    type View = HotkeyPickerDialogDialogView;
}
