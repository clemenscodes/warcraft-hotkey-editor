use dioxus::prelude::{EventHandler, Props};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;
use hotkey_editor_application::key::KeyCode;
use std::collections::BTreeMap;

#[derive(Props, Clone, PartialEq)]
pub struct PickerDialogView {
    #[props(into)]
    pub title: String,
    pub current_code: KeyCode,
    pub conflicts: BTreeMap<KeyCode, Vec<String>>,
    pub open_state: bool,
    pub pick_handler: EventHandler<KeyCode>,
    pub close_handler: EventHandler<()>,
}

impl Layer for PickerDialogView {
    type Layer = PresentationLayer;
}

impl View for PickerDialogView {}
