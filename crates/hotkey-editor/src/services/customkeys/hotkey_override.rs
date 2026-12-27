use hotkey_editor_application::game_reference::GameReference;
use keybind_core_custom_keys::CustomKeys;
use keybind_core_hotkey::HotkeyToken;
use keybind_core_layout::GridLayout;
use keybind_core_modification::hotkey::{CardHotkeys, HotkeyConflict};
use keybind_core_slot::{CardContext, SlotIdentity};
use warcraft_core_identity::ObjectIdentity;

pub(crate) fn detect_conflict(
    game_reference: &GameReference,
    container_slots: &[SlotIdentity],
    target_object: ObjectIdentity,
    proposed_token: HotkeyToken,
    custom_keys: Option<&CustomKeys>,
    layout: GridLayout,
    is_research_context: bool,
) -> Option<HotkeyConflict> {
    let card_context = if is_research_context {
        CardContext::ResearchMenu
    } else {
        CardContext::CommandCard
    };
    let card_hotkeys = CardHotkeys::from((layout, card_context));
    card_hotkeys.maybe_conflict(
        game_reference.catalog(),
        custom_keys?,
        container_slots,
        target_object,
        proposed_token,
    )
}
