pub mod components;
mod model;
mod presentation;
mod state;
mod view;

pub use state::{KeyPickerCell, KeyPickerCellState};
pub use view::KeyPickerDialogView;

use crate::components::app::components::shell::components::warcraft_dialog::WarcraftDialog;
use components::key_picker_body::KeyPickerBodyView;
use dioxus::prelude::{Element, component, rsx};
use frame_infrastructure_region_dioxus::EmptyRegion;
use model::KeyPickerDialogModel;
use presentation::{KeyPickerDialogPresentation, use_key_picker_dialog_presentation};
use tw_macro::assert_component;

#[component]
pub fn KeyPickerDialog(props: KeyPickerDialogView) -> Element {
    let model = KeyPickerDialogModel::from(&props);
    let KeyPickerDialogPresentation {
        open_state,
        title,
        columns,
        pick_handler,
        close_handler,
        open_change_handler,
    } = use_key_picker_dialog_presentation(&model);
    let body = KeyPickerBodyView {
        columns,
        pick_handler,
        close_handler,
    };
    rsx! {
        WarcraftDialog::<KeyPickerBodyView,EmptyRegion> {
            title,
            body,
            open_state,
            open_change_handler,
        }
    }
}

assert_component!(KeyPickerDialog);
