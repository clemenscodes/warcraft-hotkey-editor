use super::cell::KeyColumn;
use super::view::KeyPickerBoardView;
use dioxus::prelude::{EventHandler, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_core_key::KeyCode;

#[derive(Props, Clone, PartialEq)]
pub struct KeyPickerBoardModel {
    pub columns: Vec<KeyColumn>,
    pub on_pick: EventHandler<KeyCode>,
    pub on_close: EventHandler<()>,
}

impl From<&KeyPickerBoardView> for KeyPickerBoardModel {
    fn from(view: &KeyPickerBoardView) -> Self {
        let KeyPickerBoardView {
            columns,
            on_pick,
            on_close,
        } = view.clone();
        Self {
            columns,
            on_pick,
            on_close,
        }
    }
}

impl Layer for KeyPickerBoardModel {
    type Layer = PresentationLayer;
}

impl Model for KeyPickerBoardModel {
    type View = KeyPickerBoardView;
}
