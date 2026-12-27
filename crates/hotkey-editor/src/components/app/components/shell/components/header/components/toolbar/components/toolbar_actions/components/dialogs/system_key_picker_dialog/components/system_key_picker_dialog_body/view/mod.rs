use super::SystemKeyPickerDialogBody;
use crate::components::app::components::shell::components::key_picker_board::KeyColumn;
use browser_application::frame::Region;
use dioxus::prelude::{Element, EventHandler, rsx};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;
use warcraft_keybinds::KeyCode;

#[derive(Clone, PartialEq, Default)]
pub struct SystemKeyPickerDialogBodyView {
    pub columns: Vec<KeyColumn>,
    pub on_pick: EventHandler<KeyCode>,
    pub on_close: EventHandler<()>,
}

impl Layer for SystemKeyPickerDialogBodyView {
    type Layer = PresentationLayer;
}

impl View for SystemKeyPickerDialogBodyView {}

impl Region for SystemKeyPickerDialogBodyView {
    type Output = Element;
    fn render(&self) -> Self::Output {
        let columns = self.columns.clone();
        let on_pick = self.on_pick;
        let on_close = self.on_close;
        rsx! {
            SystemKeyPickerDialogBody {
                columns,
                on_pick,
                on_close,
            }
        }
    }
}
