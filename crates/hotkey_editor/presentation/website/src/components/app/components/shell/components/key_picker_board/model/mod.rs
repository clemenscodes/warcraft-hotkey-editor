use super::cell::KeyColumn;
use super::view::KeyPickerBoardView;
use dioxus::prelude::EventHandler;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
use hotkey_editor_application::key::KeyCode;

#[derive(Clone, PartialEq)]
pub struct KeyPickerBoardModel {
    pub columns: Vec<KeyColumn>,
    pub pick_handler: EventHandler<KeyCode>,
}

impl From<&KeyPickerBoardView> for KeyPickerBoardModel {
    fn from(view: &KeyPickerBoardView) -> Self {
        let KeyPickerBoardView {
            columns,
            pick_handler,
        } = view.clone();
        Self {
            columns,
            pick_handler,
        }
    }
}

impl Layer for KeyPickerBoardModel {
    type Layer = PresentationLayer;
}

impl Model for KeyPickerBoardModel {
    type View = KeyPickerBoardView;
}
