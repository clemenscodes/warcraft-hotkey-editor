use dioxus::prelude::EventHandler;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;
use keybind_application::system_hotkey::KeyConflicts;
use warcraft_core_key::KeyCode;

#[derive(Clone, PartialEq)]
pub struct PickerDialogView {
    pub title: String,
    pub current_code: KeyCode,
    pub conflicts: KeyConflicts,
    pub open: bool,
    pub on_pick: EventHandler<KeyCode>,
    pub on_close: EventHandler<()>,
}

impl Layer for PickerDialogView {
    type Layer = PresentationLayer;
}

impl View for PickerDialogView {}
