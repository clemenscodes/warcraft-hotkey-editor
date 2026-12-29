use super::model::UpgradePositionPickerDialogModel;
use dioxus::prelude::Callback;
use hotkey_editor_application::identity::ObjectIdentity;
use hotkey_editor_application::slot::SlotIdentity;
use std::sync::Arc;

pub(super) struct OpenHotkeyUpgradePositionPickerDialog {
    pub(super) title: String,
    pub(super) upgrade_unit_identity: ObjectIdentity,
    pub(super) picker_slots: Arc<[SlotIdentity]>,
    pub(super) open_change_handler: Callback<bool>,
}

pub(super) fn use_upgrade_position_picker_dialog(
    props: &UpgradePositionPickerDialogModel,
) -> Option<OpenHotkeyUpgradePositionPickerDialog> {
    let upgrade_unit_identity = props.upgrade_unit_identity.filter(|_| props.open_state);
    upgrade_unit_identity.map(
        |upgrade_unit_identity| OpenHotkeyUpgradePositionPickerDialog {
            title: format!("Position: {} (upgraded)", props.display_name),
            upgrade_unit_identity,
            picker_slots: props.picker_slots.clone(),
            open_change_handler: props.open_change_handler,
        },
    )
}
