mod model;
mod view;

pub use view::SystemKeyPickerDialogBodyView;
mod style;

use crate::components::app::components::shell::components::picker_board_host::PickerBoardHost;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::SystemKeyPickerDialogBodyModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn SystemKeyPickerDialogBody(props: SystemKeyPickerDialogBodyView) -> Element {
    let model = SystemKeyPickerDialogBodyModel::from(&props);
    let columns = model.columns;
    let pick_handler = model.pick_handler;
    let close_handler = model.close_handler;
    rsx! {
        div {
            class: CLASS,
            PickerBoardHost {
                columns,
                pick_handler,
                close_handler,
            }
        }
    }
}

assert_component!(SystemKeyPickerDialogBody);
