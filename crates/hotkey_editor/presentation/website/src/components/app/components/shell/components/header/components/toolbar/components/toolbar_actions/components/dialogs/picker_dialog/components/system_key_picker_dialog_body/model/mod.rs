use super::view::SystemKeyPickerDialogBodyView;
use crate::components::app::components::shell::components::key_picker_board::KeyColumn;
use dioxus::prelude::EventHandler;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
use hotkey_editor_application::key::KeyCode;

#[derive(Clone, PartialEq)]
pub struct SystemKeyPickerDialogBodyModel {
    pub columns: Vec<KeyColumn>,
    pub pick_handler: EventHandler<KeyCode>,
    pub close_handler: EventHandler<()>,
}

impl From<&SystemKeyPickerDialogBodyView> for SystemKeyPickerDialogBodyModel {
    fn from(view: &SystemKeyPickerDialogBodyView) -> Self {
        let SystemKeyPickerDialogBodyView {
            columns,
            pick_handler,
            close_handler,
        } = view.clone();
        Self {
            columns,
            pick_handler,
            close_handler,
        }
    }
}

impl Layer for SystemKeyPickerDialogBodyModel {
    type Layer = PresentationLayer;
}

impl Model for SystemKeyPickerDialogBodyModel {
    type View = SystemKeyPickerDialogBodyView;
}
