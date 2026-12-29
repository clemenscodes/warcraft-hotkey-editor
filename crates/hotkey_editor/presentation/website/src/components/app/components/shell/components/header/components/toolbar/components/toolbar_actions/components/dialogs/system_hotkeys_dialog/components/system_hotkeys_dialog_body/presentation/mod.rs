use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::dialogs::system_hotkeys_dialog::components::system_hotkeys_dialog_body::components::system_hotkeys_body::components::category_hotkeys::components::inventory_hotkeys_view::components::inventory_grid::InventoryDragFollower;
use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::dialogs::system_hotkeys_dialog::state::use_system_hotkeys_dialog_state;
use dioxus::prelude::{Signal};
use hotkey_editor_application::system_hotkey::SystemHotkeyCategory;

pub(super) struct SystemHotkeysDialogBodyParts {
    pub(super) active_category: Signal<SystemHotkeyCategory>,
    pub(super) drag_follower: Signal<Option<InventoryDragFollower>>,
}

pub(super) fn use_system_hotkeys_dialog_body() -> SystemHotkeysDialogBodyParts {
    let state = use_system_hotkeys_dialog_state();
    let active_category = state.active_category();
    let drag_follower = state.drag_follower();
    SystemHotkeysDialogBodyParts {
        active_category,
        drag_follower,
    }
}
