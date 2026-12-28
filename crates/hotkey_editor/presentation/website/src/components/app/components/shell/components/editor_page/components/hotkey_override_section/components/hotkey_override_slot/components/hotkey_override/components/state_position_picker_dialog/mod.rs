pub mod components;
mod model;
mod presentation;
mod style;
mod view;

pub use view::StatePositionPickerDialogView;

use crate::components::app::components::shell::components::warcraft_dialog::WarcraftDialog;
use components::hotkey_alternative_position_picker_dialog_body::HotkeyAlternativePositionPickerDialogBodyView;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use frame_infrastructure_region_dioxus::EmptyRegion;
use model::StatePositionPickerDialogModel;
use presentation::OpenHotkeyAlternativePositionPickerDialog;
use presentation::use_state_position_picker_dialog;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn StatePositionPickerDialog(props: StatePositionPickerDialogView) -> Element {
    let model = StatePositionPickerDialogModel::from(&props);
    let dialog = use_state_position_picker_dialog(&model);
    let Some(dialog) = dialog else {
        return rsx! {};
    };
    let OpenHotkeyAlternativePositionPickerDialog {
        title,
        open_change_handler,
    } = dialog;
    let object_identity = model.object_identity;
    let picker_slots = model.picker_slots.clone();
    let body = HotkeyAlternativePositionPickerDialogBodyView {
        object_identity,
        picker_slots,
    };
    rsx! {
        div {
            class: CLASS,
            WarcraftDialog::<HotkeyAlternativePositionPickerDialogBodyView,EmptyRegion> {
                title,
                body,
                open_state: true,
                open_change_handler,
            }
        }
    }
}

assert_component!(StatePositionPickerDialog);
