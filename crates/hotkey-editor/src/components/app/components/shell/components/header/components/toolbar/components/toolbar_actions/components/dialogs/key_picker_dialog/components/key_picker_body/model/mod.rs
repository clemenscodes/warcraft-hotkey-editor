use super::view::KeyPickerBodyView;
use crate::components::app::components::shell::components::key_picker_board::KeyColumn;
use dioxus::prelude::{EventHandler, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_core_key::KeyCode;

#[derive(Props, Clone, PartialEq)]
pub struct KeyPickerBodyModel {
    pub columns: Vec<KeyColumn>,
    pub on_pick: EventHandler<KeyCode>,
    pub on_close: EventHandler<()>,
}

impl From<&KeyPickerBodyView> for KeyPickerBodyModel {
    fn from(view: &KeyPickerBodyView) -> Self {
        let KeyPickerBodyView {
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

impl Layer for KeyPickerBodyModel {
    type Layer = PresentationLayer;
}

impl Model for KeyPickerBodyModel {
    type View = KeyPickerBodyView;
}
