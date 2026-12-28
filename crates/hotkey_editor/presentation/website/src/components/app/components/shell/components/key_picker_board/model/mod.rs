use super::cell::KeyColumn;
use super::view::KeyPickerBoardView;
use dioxus::prelude::EventHandler;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_core_key::KeyCode;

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
