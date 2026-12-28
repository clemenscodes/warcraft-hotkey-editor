mod model;
mod view;

pub use view::HotkeyPickerDialogDialogView;

use dioxus::prelude::{Element, component, rsx};

use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::dialogs::key_picker_dialog::KeyPickerDialog;
use tw_macro::assert_component;

use model::HotkeyPickerDialogDialogModel;

#[component]
pub fn HotkeyPickerDialog(props: HotkeyPickerDialogDialogView) -> Element {
    let model = HotkeyPickerDialogDialogModel::from(&props);
    if !model.visibility {
        return rsx! {};
    }
    let HotkeyPickerDialogDialogModel {
        title,
        rows,
        pick_handler,
        close_handler,
        ..
    } = model;
    rsx! {
        KeyPickerDialog {
            title,
            rows,
            open_state: true,
            conflict_permission: false,
            pick_handler,
            close_handler,
        }
    }
}

assert_component!(HotkeyPickerDialog);
