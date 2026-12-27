use super::state::KeyPickerCell;
use super::view::KeyPickerDialogView;
use dioxus::prelude::{EventHandler, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use keybind_core_hotkey::HotkeyToken;

#[derive(Props, Clone, PartialEq)]
pub struct KeyPickerDialogModel {
    #[props(into)]
    pub title: String,
    pub rows: Vec<Vec<KeyPickerCell>>,
    pub open: bool,
    #[props(default = false)]
    pub allow_conflict_pick: bool,
    pub on_pick: EventHandler<HotkeyToken>,
    pub on_close: EventHandler<()>,
}

impl From<&KeyPickerDialogView> for KeyPickerDialogModel {
    fn from(view: &KeyPickerDialogView) -> Self {
        let KeyPickerDialogView {
            title,
            rows,
            open,
            allow_conflict_pick,
            on_pick,
            on_close,
        } = view.clone();
        Self {
            title,
            rows,
            open,
            allow_conflict_pick,
            on_pick,
            on_close,
        }
    }
}

impl Layer for KeyPickerDialogModel {
    type Layer = PresentationLayer;
}

impl Model for KeyPickerDialogModel {
    type View = KeyPickerDialogView;
}
