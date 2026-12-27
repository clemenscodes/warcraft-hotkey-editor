use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;
use std::collections::HashMap;
use warcraft_keybinds::KeyCode;

#[derive(Clone, PartialEq)]
pub struct SystemKeyPickerDialogView {
    pub title: String,
    pub current_code: KeyCode,
    pub conflicts: HashMap<KeyCode, Vec<String>>,
    pub open: bool,
    pub on_pick: EventHandler<KeyCode>,
    pub on_close: EventHandler<()>,
}

impl Layer for SystemKeyPickerDialogView {
    type Layer = PresentationLayer;
}

impl View for SystemKeyPickerDialogView {}
