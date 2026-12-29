use dioxus::prelude::{EventHandler, Props};
use hotkey_editor_application::hotkey::HotkeyToken;
use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::dialogs::key_picker_dialog::KeyPickerCell;
use domain_driven_design_application::view::View;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::layer::Layer;

#[derive(Props, Clone, PartialEq)]
pub struct HotkeyPickerDialogDialogView {
    pub visibility: bool,
    pub title: String,
    pub rows: Vec<Vec<KeyPickerCell>>,
    pub pick_handler: EventHandler<HotkeyToken>,
    pub close_handler: EventHandler<()>,
}

impl Layer for HotkeyPickerDialogDialogView {
    type Layer = PresentationLayer;
}

impl View for HotkeyPickerDialogDialogView {}
