use super::view::KeyPickerRowView;
use crate::components::app::components::shell::components::key_picker_board::KeyCell;
use dioxus::prelude::{EventHandler, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_core_key::KeyCode;

#[derive(Props, Clone, PartialEq)]
pub struct KeyPickerRowModel {
    pub keys: Vec<KeyCell>,
    pub on_pick: EventHandler<KeyCode>,
}

impl From<&KeyPickerRowView> for KeyPickerRowModel {
    fn from(view: &KeyPickerRowView) -> Self {
        let KeyPickerRowView { keys, on_pick } = view.clone();
        Self { keys, on_pick }
    }
}

impl Layer for KeyPickerRowModel {
    type Layer = PresentationLayer;
}

impl Model for KeyPickerRowModel {
    type View = KeyPickerRowView;
}
