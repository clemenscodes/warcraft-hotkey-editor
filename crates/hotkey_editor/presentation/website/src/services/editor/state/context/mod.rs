use dioxus::prelude::{Signal, use_context, use_context_provider, use_signal};
use hotkey_editor_application::grid::TierSelection;
use hotkey_editor_application::identity::ObjectIdentity;
use hotkey_editor_application::slot::SlotIdentity;
use hotkey_editor_application::unit::RaceSelection;
use hotkey_editor_application::unit::SearchField;
use hotkey_editor_application::unit::UnitKind;
use std::collections::HashSet;

use crate::services::editor::state::EditorState;

pub(crate) fn use_editor_state() -> EditorState {
    use_context()
}

pub(crate) fn use_editor_state_provider(hotkey_update_state: Signal<bool>) -> EditorState {
    let selected_slot = use_signal::<Option<SlotIdentity>>(|| None);
    let selected_unit = use_signal::<Option<ObjectIdentity>>(|| None);
    let selected_hero_level = use_signal::<u32>(|| 1);
    let research_selection = use_signal::<bool>(|| false);
    let uproot_selection = use_signal::<bool>(|| false);
    let hotkey_assign_request = use_signal::<bool>(|| false);
    let tier_overrides = use_signal(TierSelection::default);
    let search_field = use_signal(SearchField::default);
    let collapsed_categories = use_signal::<HashSet<UnitKind>>(HashSet::new);
    let active_category = use_signal::<UnitKind>(|| UnitKind::Soldier);
    let abilityless_unit_visibility = use_signal::<bool>(|| false);
    let variant_expansion = use_signal::<bool>(|| false);
    let search_race_scope = use_signal(RaceSelection::default);
    let footer_concealment = use_signal::<bool>(|| false);
    let search_dialog_state = use_signal::<bool>(|| false);
    let editor_state = EditorState {
        selected_slot,
        selected_unit,
        selected_hero_level,
        research_selection,
        uproot_selection,
        hotkey_assign_request,
        tier_overrides,
        search_field,
        collapsed_categories,
        active_category,
        abilityless_unit_visibility,
        variant_expansion,
        search_race_scope,
        hotkey_update_state,
        footer_concealment,
        search_dialog_state,
    };
    use_context_provider(|| editor_state);
    editor_state
}
