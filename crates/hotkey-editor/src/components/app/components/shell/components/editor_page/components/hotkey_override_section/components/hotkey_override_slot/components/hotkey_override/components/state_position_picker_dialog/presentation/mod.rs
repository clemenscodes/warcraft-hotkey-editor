use super::model::StatePositionPickerDialogModel;
use dioxus::prelude::Callback;

pub(super) struct OpenHotkeyAltPositionPickerDialog {
    pub(super) title: String,
    pub(super) on_open_change: Callback<bool>,
}

pub(super) fn use_state_position_picker_dialog(
    props: &StatePositionPickerDialogModel,
) -> Option<OpenHotkeyAltPositionPickerDialog> {
    if !props.open {
        return None;
    }
    let title = format!("Position: {}", props.display_name);
    let on_open_change = props.on_open_change;
    let dialog = OpenHotkeyAltPositionPickerDialog {
        title,
        on_open_change,
    };
    Some(dialog)
}
