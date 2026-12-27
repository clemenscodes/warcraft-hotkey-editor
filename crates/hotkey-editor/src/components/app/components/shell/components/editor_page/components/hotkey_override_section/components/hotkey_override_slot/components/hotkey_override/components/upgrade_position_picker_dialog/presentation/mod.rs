use super::model::UpgradePositionPickerDialogModel;
use dioxus::prelude::Callback;
use keybind_core_slot::SlotIdentity;
use std::rc::Rc;
use warcraft_core_identity::ObjectIdentity;

pub(super) struct OpenHotkeyUpgradePositionPickerDialog {
    pub(super) title: String,
    pub(super) upgrade_unit_id: ObjectIdentity,
    pub(super) picker_slots: Rc<[SlotIdentity]>,
    pub(super) on_open_change: Callback<bool>,
}

pub(super) fn use_upgrade_position_picker_dialog(
    props: &UpgradePositionPickerDialogModel,
) -> Option<OpenHotkeyUpgradePositionPickerDialog> {
    if !props.open {
        return None;
    }
    let upgrade_unit_id = props.upgrade_unit_id?;
    let title = format!("Position: {} (upgraded)", props.display_name);
    let picker_slots = props.picker_slots.clone();
    let on_open_change = props.on_open_change;
    let dialog = OpenHotkeyUpgradePositionPickerDialog {
        title,
        upgrade_unit_id,
        picker_slots,
        on_open_change,
    };
    Some(dialog)
}
