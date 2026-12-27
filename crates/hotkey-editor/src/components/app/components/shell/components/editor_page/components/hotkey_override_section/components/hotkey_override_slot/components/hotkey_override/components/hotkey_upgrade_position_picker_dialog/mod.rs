pub mod components;
mod model;
mod presentation;
mod style;
mod view;

pub use view::HotkeyUpgradePositionPickerDialogView;

use crate::components::app::components::shell::components::warcraft_dialog::WarcraftDialog;
use components::hotkey_upgrade_position_picker_body::HotkeyUpgradePositionPickerBodyView;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use frame_infrastructure_region_dioxus::EmptyRegion;
use model::HotkeyUpgradePositionPickerDialogModel;
use presentation::OpenHotkeyUpgradePositionPickerDialog;
use presentation::use_hotkey_upgrade_position_picker_dialog;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn HotkeyUpgradePositionPickerDialog(props: HotkeyUpgradePositionPickerDialogModel) -> Element {
    let dialog = use_hotkey_upgrade_position_picker_dialog(&props);
    let Some(dialog) = dialog else {
        return rsx! {};
    };
    let OpenHotkeyUpgradePositionPickerDialog {
        title,
        upgrade_unit_id,
        picker_slots,
        on_open_change,
    } = dialog;
    let body = HotkeyUpgradePositionPickerBodyView {
        upgrade_unit_id,
        picker_slots,
    };
    rsx! {
        div {
            class: CLASS,
            WarcraftDialog::<HotkeyUpgradePositionPickerBodyView,EmptyRegion> {
                title,
                body,
                open: true,
                on_open_change,
            }
        }
    }
}

assert_component!(HotkeyUpgradePositionPickerDialog);
