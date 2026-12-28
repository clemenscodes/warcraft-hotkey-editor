pub mod components;
mod data;
mod model;
mod presentation;
mod view;

pub use view::PickerDialogView;
mod state;

use crate::components::app::components::shell::components::warcraft_dialog::WarcraftDialog;
use components::system_key_picker_dialog_body::SystemKeyPickerDialogBodyView;
use dioxus::prelude::{Element, component, rsx};
use frame_infrastructure_region_dioxus::EmptyRegion;
use model::PickerDialogModel;
use presentation::SystemKeyPickerDialogShell;
use presentation::use_system_key_picker;
use tw_macro::assert_component;

#[component]
pub fn PickerDialog(props: PickerDialogView) -> Element {
    let model = PickerDialogModel::from(&props);
    let model = use_system_key_picker(&model);
    let SystemKeyPickerDialogShell {
        open_state,
        open_change_handler,
        title,
        columns,
        pick_handler,
        board_close_handler,
    } = SystemKeyPickerDialogShell::from(&model);
    let body = SystemKeyPickerDialogBodyView {
        columns,
        pick_handler,
        close_handler: board_close_handler,
    };
    rsx! {
        WarcraftDialog::<SystemKeyPickerDialogBodyView,EmptyRegion> {
            title,
            body,
            open_state,
            open_change_handler,
        }
    }
}

assert_component!(PickerDialog);
