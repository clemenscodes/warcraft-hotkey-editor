use dioxus::prelude::{EventHandler, Props};
use keybind_core_hotkey::HotkeyToken;
use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::dialogs::key_picker_dialog::KeyPickerCell;
use domain_driven_design_core::view::View;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::layer::Layer;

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
