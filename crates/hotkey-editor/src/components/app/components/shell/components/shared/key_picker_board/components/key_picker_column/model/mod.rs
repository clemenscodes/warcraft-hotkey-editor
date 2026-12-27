use super::view::KeyPickerColumnView;
use crate::components::app::components::shell::components::shared::key_picker_board::KeyCell;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;
use warcraft_keybinds::KeyCode;

#[derive(Props, Clone, PartialEq)]
pub struct KeyPickerColumnModel {
    pub rows: Vec<Vec<KeyCell>>,
    pub on_pick: EventHandler<KeyCode>,
}

impl From<&KeyPickerColumnView> for KeyPickerColumnModel {
    fn from(view: &KeyPickerColumnView) -> Self {
        let KeyPickerColumnView { rows, on_pick } = view.clone();
        Self { rows, on_pick }
    }
}

impl Layer for KeyPickerColumnModel {
    type Layer = PresentationLayer;
}

impl Model for KeyPickerColumnModel {
    type View = KeyPickerColumnView;
}
