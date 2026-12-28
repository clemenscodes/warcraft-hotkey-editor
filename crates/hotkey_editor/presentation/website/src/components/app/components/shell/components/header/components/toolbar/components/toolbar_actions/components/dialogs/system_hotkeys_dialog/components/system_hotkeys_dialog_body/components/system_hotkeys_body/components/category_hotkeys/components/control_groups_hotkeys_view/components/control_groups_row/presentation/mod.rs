use dioxus::prelude::{Asset, asset, manganis};
use warcraft_core_hotkey::SlotGroup;
use warcraft_core_hotkey::SystemHotkeySlot;
use warcraft_core_identity::ObjectIdentity;

const SLOT_FRAME_GOLD: Asset = asset!("/assets/webui/widgets/listitems/list-item-focus-border.png");

#[derive(Clone, PartialEq)]
pub(super) struct SlotButtonEntry {
    pub(super) slot_label: String,
    pub(super) section_identity: ObjectIdentity,
}

pub(super) struct ControlGroupsRowModel {
    pub(super) frame: String,
    pub(super) slots: Vec<SlotButtonEntry>,
}

pub(super) fn use_control_groups_row() -> ControlGroupsRowModel {
    let frame_address = SLOT_FRAME_GOLD;
    let frame = format!("--wc3-slot-frame: url('{frame_address}');");
    let slots = SystemHotkeySlot::resolve_group(SlotGroup::ControlGroup)
        .iter()
        .map(|slot| {
            let slot_label = slot.label().to_string();
            let section_identity = slot.section();
            SlotButtonEntry {
                slot_label,
                section_identity,
            }
        })
        .collect();
    ControlGroupsRowModel { frame, slots }
}
