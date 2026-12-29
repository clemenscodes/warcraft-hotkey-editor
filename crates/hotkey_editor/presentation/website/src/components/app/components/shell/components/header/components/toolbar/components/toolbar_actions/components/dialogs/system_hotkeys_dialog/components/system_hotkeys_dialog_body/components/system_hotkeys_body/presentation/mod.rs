use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::dialogs::system_hotkeys_dialog::state::use_system_hotkeys_dialog_state;
use dioxus::prelude::{ReadableExt};
use hotkey_editor_application::system_hotkey::SystemHotkeyCategory;

pub(super) struct SystemHotkeysBodyPresentation {
    pub(super) category: SystemHotkeyCategory,
}

pub(super) fn use_system_hotkeys_body() -> SystemHotkeysBodyPresentation {
    let state = use_system_hotkeys_dialog_state();
    let active_category = state.active_category();
    let category = *active_category.read();
    SystemHotkeysBodyPresentation { category }
}
