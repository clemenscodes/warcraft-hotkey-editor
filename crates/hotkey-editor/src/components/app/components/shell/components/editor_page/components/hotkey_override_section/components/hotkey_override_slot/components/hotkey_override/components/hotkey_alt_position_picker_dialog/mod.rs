pub mod components;
mod model;
mod presentation;
mod style;
mod view;

pub use view::HotkeyAltPositionPickerDialogView;

use crate::components::app::components::shell::components::warcraft_dialog::WarcraftDialog;
use components::hotkey_alt_position_picker_dialog_body::HotkeyAltPositionPickerDialogBodyView;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use frame_infrastructure_region_dioxus::EmptyRegion;
use model::HotkeyAltPositionPickerDialogModel;
use presentation::OpenHotkeyAltPositionPickerDialog;
use presentation::use_hotkey_alt_position_picker_dialog;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn HotkeyAltPositionPickerDialog(props: HotkeyAltPositionPickerDialogModel) -> Element {
    let dialog = use_hotkey_alt_position_picker_dialog(&props);
    let Some(dialog) = dialog else {
        return rsx! {};
    };
    let OpenHotkeyAltPositionPickerDialog {
        title,
        on_open_change,
    } = dialog;
    let object_id = props.object_id;
    let picker_slots = props.picker_slots.clone();
    let body = HotkeyAltPositionPickerDialogBodyView {
        object_id,
        picker_slots,
    };
    rsx! {
        div {
            class: CLASS,
            WarcraftDialog::<HotkeyAltPositionPickerDialogBodyView,EmptyRegion> {
                title,
                body,
                open: true,
                on_open_change,
            }
        }
    }
}

assert_component!(HotkeyAltPositionPickerDialog);
