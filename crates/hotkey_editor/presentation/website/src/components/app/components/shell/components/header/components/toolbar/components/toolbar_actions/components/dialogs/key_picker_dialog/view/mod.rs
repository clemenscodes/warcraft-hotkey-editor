use super::state::KeyPickerCell;
use dioxus::prelude::{EventHandler, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;
use keybind_core_hotkey::HotkeyToken;

#[derive(Props, Clone, PartialEq)]
pub struct KeyPickerDialogView {
    #[props(into)]
    pub title: String,
    pub rows: Vec<Vec<KeyPickerCell>>,
    pub open_state: bool,
    #[props(default = false)]
    pub conflict_permission: bool,
    pub pick_handler: EventHandler<HotkeyToken>,
    pub close_handler: EventHandler<()>,
}

impl Layer for KeyPickerDialogView {
    type Layer = PresentationLayer;
}

impl View for KeyPickerDialogView {}
