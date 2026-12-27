use super::view::PickerDialogView;
use dioxus::prelude::{EventHandler, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use std::collections::HashMap;
use warcraft_keybinds::KeyCode;

#[derive(Props, Clone, PartialEq)]
pub struct PickerDialogModel {
    #[props(into)]
    pub title: String,
    pub current_code: KeyCode,
    pub conflicts: HashMap<KeyCode, Vec<String>>,
    pub open: bool,
    pub on_pick: EventHandler<KeyCode>,
    pub on_close: EventHandler<()>,
}

impl From<&PickerDialogView> for PickerDialogModel {
    fn from(view: &PickerDialogView) -> Self {
        let PickerDialogView {
            title,
            current_code,
            conflicts,
            open,
            on_pick,
            on_close,
        } = view.clone();
        Self {
            title,
            current_code,
            conflicts,
            open,
            on_pick,
            on_close,
        }
    }
}

impl Layer for PickerDialogModel {
    type Layer = PresentationLayer;
}

impl Model for PickerDialogModel {
    type View = PickerDialogView;
}
