use super::view::KeyPickerKeyView;
use crate::components::app::components::shell::components::shared::key_picker_board::KeyCell;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;
use warcraft_keybinds::KeyCode;

#[derive(Props, Clone, PartialEq)]
pub struct KeyPickerKeyModel {
    pub cell: KeyCell,
    pub on_pick: EventHandler<KeyCode>,
}

impl From<&KeyPickerKeyView> for KeyPickerKeyModel {
    fn from(view: &KeyPickerKeyView) -> Self {
        let KeyPickerKeyView { cell, on_pick } = view.clone();
        Self { cell, on_pick }
    }
}

impl Layer for KeyPickerKeyModel {
    type Layer = PresentationLayer;
}

impl Model for KeyPickerKeyModel {
    type View = KeyPickerKeyView;
}
