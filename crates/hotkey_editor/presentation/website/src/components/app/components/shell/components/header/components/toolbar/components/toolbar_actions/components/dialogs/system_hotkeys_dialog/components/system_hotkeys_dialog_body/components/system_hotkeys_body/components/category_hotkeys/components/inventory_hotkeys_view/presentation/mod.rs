use hotkey_editor_application::system_hotkey::SystemHotkeyCategory;

pub(super) struct InventoryHotkeysViewModel {
    pub(super) caption: &'static str,
}

pub(super) fn use_inventory_hotkeys_view() -> InventoryHotkeysViewModel {
    let caption = SystemHotkeyCategory::Inventory
        .maybe_caption()
        .unwrap_or_default();
    InventoryHotkeysViewModel { caption }
}
