use super::model::StatePositionPickerDialogModel;
use dioxus::prelude::Callback;

pub(super) struct OpenHotkeyAlternativePositionPickerDialog {
    pub(super) title: String,
    pub(super) open_change_handler: Callback<bool>,
}

pub(super) fn use_state_position_picker_dialog(
    props: &StatePositionPickerDialogModel,
) -> Option<OpenHotkeyAlternativePositionPickerDialog> {
    if !props.open_state {
        return None;
    }
    let title = format!("Position: {}", props.display_name);
    let open_change_handler = props.open_change_handler;
    let dialog = OpenHotkeyAlternativePositionPickerDialog {
        title,
        open_change_handler,
    };
    Some(dialog)
}
