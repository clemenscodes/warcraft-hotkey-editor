use super::SystemKeyPickerDialogBody;
use crate::components::app::components::shell::components::key_picker_board::KeyColumn;
use browser_application::frame::Region;
use dioxus::prelude::{Element, EventHandler, Props, rsx};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;
use hotkey_editor_application::key::KeyCode;

#[derive(Props, Clone, PartialEq, Default)]
pub struct SystemKeyPickerDialogBodyView {
    pub columns: Vec<KeyColumn>,
    pub pick_handler: EventHandler<KeyCode>,
    pub close_handler: EventHandler<()>,
}

impl Layer for SystemKeyPickerDialogBodyView {
    type Layer = PresentationLayer;
}

impl View for SystemKeyPickerDialogBodyView {}

impl Region for SystemKeyPickerDialogBodyView {
    type Output = Element;
    fn render(&self) -> Self::Output {
        let columns = self.columns.clone();
        let pick_handler = self.pick_handler;
        let close_handler = self.close_handler;
        rsx! {
            SystemKeyPickerDialogBody {
                columns,
                pick_handler,
                close_handler,
            }
        }
    }
}
