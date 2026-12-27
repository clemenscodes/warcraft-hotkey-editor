use dioxus::prelude::{EventHandler};
use keybind_core_hotkey::HotkeyToken;
use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::dialogs::key_picker_dialog::KeyPickerCell;
use domain_driven_design_core::view::View;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::layer::Layer;

#[derive(Clone, PartialEq)]
pub struct HotkeyPickerDialogDialogView {
    pub visible: bool,
    pub title: String,
    pub rows: Vec<Vec<KeyPickerCell>>,
    pub on_pick: EventHandler<HotkeyToken>,
    pub on_close: EventHandler<()>,
}

impl Layer for HotkeyPickerDialogDialogView {
    type Layer = PresentationLayer;
}

impl View for HotkeyPickerDialogDialogView {}
