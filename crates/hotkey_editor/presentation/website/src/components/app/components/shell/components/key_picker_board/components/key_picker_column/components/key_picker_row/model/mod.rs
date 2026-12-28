use super::view::KeyPickerRowView;
use crate::components::app::components::shell::components::key_picker_board::KeyCell;
use dioxus::prelude::EventHandler;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_core_key::KeyCode;

#[derive(Clone, PartialEq)]
pub struct KeyPickerRowModel {
    pub keys: Vec<KeyCell>,
    pub pick_handler: EventHandler<KeyCode>,
}

impl From<&KeyPickerRowView> for KeyPickerRowModel {
    fn from(view: &KeyPickerRowView) -> Self {
        let KeyPickerRowView { keys, pick_handler } = view.clone();
        Self { keys, pick_handler }
    }
}

impl Layer for KeyPickerRowModel {
    type Layer = PresentationLayer;
}

impl Model for KeyPickerRowModel {
    type View = KeyPickerRowView;
}
