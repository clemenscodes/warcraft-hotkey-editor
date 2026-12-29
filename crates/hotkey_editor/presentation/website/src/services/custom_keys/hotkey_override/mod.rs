use crate::services::custom_keys::service::CustomKeysService;
use hotkey_editor_application::custom_keys::query::HotkeyConflictQuery;
use hotkey_editor_application::grid::layout::GridLayout;
use hotkey_editor_application::hotkey::HotkeyToken;
use hotkey_editor_application::identity::ObjectIdentity;
use hotkey_editor_application::slot::{CardContext, SlotIdentity};
use std::sync::Arc;

pub(crate) fn detect_conflict(
    custom_keys_service: &CustomKeysService,
    slot_identities: Arc<[SlotIdentity]>,
    object_identity: ObjectIdentity,
    hotkey_token: HotkeyToken,
    grid_layout: GridLayout,
    is_research_context: bool,
) -> Option<String> {
    let card_context = if is_research_context {
        CardContext::ResearchMenu
    } else {
        CardContext::CommandCard
    };
    custom_keys_service.resolve_query(HotkeyConflictQuery {
        slot_identities,
        card_context,
        grid_layout,
        object_identity,
        hotkey_token,
    })
}
