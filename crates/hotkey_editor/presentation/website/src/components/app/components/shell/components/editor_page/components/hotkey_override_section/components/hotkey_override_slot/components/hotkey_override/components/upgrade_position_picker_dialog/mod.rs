pub mod components;
mod model;
mod presentation;
mod style;
mod view;

pub use view::UpgradePositionPickerDialogView;

use crate::components::app::components::shell::components::warcraft_dialog::WarcraftDialog;
use components::hotkey_upgrade_position_picker_body::HotkeyUpgradePositionPickerBodyView;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use frame_infrastructure_region_dioxus::EmptyRegion;
use model::UpgradePositionPickerDialogModel;
use presentation::OpenHotkeyUpgradePositionPickerDialog;
use presentation::use_upgrade_position_picker_dialog;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn UpgradePositionPickerDialog(props: UpgradePositionPickerDialogView) -> Element {
    let model = UpgradePositionPickerDialogModel::from(&props);
    let dialog = use_upgrade_position_picker_dialog(&model);
    let Some(dialog) = dialog else {
        return rsx! {};
    };
    let OpenHotkeyUpgradePositionPickerDialog {
        title,
        upgrade_unit_identity,
        picker_slots,
        open_change_handler,
    } = dialog;
    let body = HotkeyUpgradePositionPickerBodyView {
        upgrade_unit_identity,
        picker_slots,
    };
    rsx! {
        div {
            class: CLASS,
            WarcraftDialog::<HotkeyUpgradePositionPickerBodyView,EmptyRegion> {
                title,
                body,
                open_state: true,
                open_change_handler,
            }
        }
    }
}

assert_component!(UpgradePositionPickerDialog);
