use hotkey_editor_application::system_hotkey::SystemHotkeyCategory;

pub(super) struct ControlGroupsHotkeysViewModel {
    pub(super) caption: &'static str,
}

pub(super) fn use_control_groups_hotkeys_view() -> ControlGroupsHotkeysViewModel {
    let caption = SystemHotkeyCategory::ControlGroup
        .maybe_caption()
        .unwrap_or_default();
    ControlGroupsHotkeysViewModel { caption }
}
