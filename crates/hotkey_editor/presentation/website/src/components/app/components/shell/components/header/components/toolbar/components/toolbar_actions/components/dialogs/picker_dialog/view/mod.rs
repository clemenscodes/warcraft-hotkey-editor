use dioxus::prelude::{EventHandler, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;
use keybind_application::system_hotkey::KeyConflicts;
use warcraft_core_key::KeyCode;

#[derive(Props, Clone, PartialEq)]
pub struct PickerDialogView {
    #[props(into)]
    pub title: String,
    pub current_code: KeyCode,
    pub conflicts: KeyConflicts,
    pub open_state: bool,
    pub pick_handler: EventHandler<KeyCode>,
    pub close_handler: EventHandler<()>,
}

impl Layer for PickerDialogView {
    type Layer = PresentationLayer;
}

impl View for PickerDialogView {}
