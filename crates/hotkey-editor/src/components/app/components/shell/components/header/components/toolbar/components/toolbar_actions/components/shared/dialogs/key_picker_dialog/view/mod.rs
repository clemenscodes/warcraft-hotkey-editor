use super::state::KeyPickerCell;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;
use warcraft_keybinds::HotkeyToken;

#[derive(Clone, PartialEq)]
pub struct KeyPickerDialogView {
    pub title: String,
    pub rows: Vec<Vec<KeyPickerCell>>,
    pub open: bool,
    pub allow_conflict_pick: bool,
    pub on_pick: EventHandler<HotkeyToken>,
    pub on_close: EventHandler<()>,
}

impl Layer for KeyPickerDialogView {
    type Layer = PresentationLayer;
}

impl View for KeyPickerDialogView {}
