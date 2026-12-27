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
pub fn KeyPickerDialog(props: KeyPickerDialogModel) -> Element {
    let KeyPickerDialogPresentation {
        open,
        title,
        columns,
        on_pick,
        on_close,
        on_open_change,
    } = use_key_picker_dialog_presentation(&props);
    let body = KeyPickerBodyView {
        columns,
        on_pick,
        on_close,
    };
    rsx! {
        WarcraftDialog::<KeyPickerBodyView,EmptyRegion> {
            title,
            body,
            open,
            on_open_change,
        }
    }
}

assert_component!(KeyPickerDialog);
