use super::components::system_hotkeys_dialog_body::components::system_hotkeys_body::components::category_hotkeys::components::inventory_hotkeys_view::components::inventory_grid::InventoryDragFollower;
use dioxus::prelude::{Signal, use_context};
use hotkey_editor_application::system_hotkey::SystemHotkeyCategory;
use hotkey_editor_application::identity::ObjectIdentity;

#[derive(Clone, Copy, PartialEq)]
pub struct SystemHotkeysDialogState {
    active_category: Signal<SystemHotkeyCategory>,
    editing_section: Signal<Option<ObjectIdentity>>,
    drag_follower: Signal<Option<InventoryDragFollower>>,
}

impl
    From<(
        Signal<SystemHotkeyCategory>,
        Signal<Option<ObjectIdentity>>,
        Signal<Option<InventoryDragFollower>>,
    )> for SystemHotkeysDialogState
{
    fn from(
        (active_category, editing_section, drag_follower): (
            Signal<SystemHotkeyCategory>,
            Signal<Option<ObjectIdentity>>,
            Signal<Option<InventoryDragFollower>>,
        ),
    ) -> Self {
        Self {
            active_category,
            editing_section,
            drag_follower,
        }
    }
}

impl SystemHotkeysDialogState {
    pub(crate) fn active_category(&self) -> Signal<SystemHotkeyCategory> {
        self.active_category
    }

    pub(crate) fn editing_section(&self) -> Signal<Option<ObjectIdentity>> {
        self.editing_section
    }

    pub(crate) fn drag_follower(&self) -> Signal<Option<InventoryDragFollower>> {
        self.drag_follower
    }
}

pub(crate) fn use_system_hotkeys_dialog_state() -> SystemHotkeysDialogState {
    use_context()
}
