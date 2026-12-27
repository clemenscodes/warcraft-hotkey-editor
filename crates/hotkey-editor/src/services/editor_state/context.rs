use dioxus::prelude::{Signal, use_context, use_context_provider, use_signal};
use keybind_application::grid::TierSelection;
use keybind_core_slot::SlotIdentity;
use std::collections::HashSet;
use warcraft_application::unit::filter::RaceSelection;
use warcraft_application::unit::filter::search::SearchField;
use warcraft_core_identity::ObjectIdentity;
use warcraft_core_unit::UnitKind;

use crate::services::editor_state::EditorState;

pub(crate) fn use_editor_state() -> EditorState {
    use_context()
}

pub(crate) fn use_editor_state_provider(update_hotkeys_on_move: Signal<bool>) -> EditorState {
    let selected_slot = use_signal::<Option<SlotIdentity>>(|| None);
    let selected_unit = use_signal::<Option<ObjectIdentity>>(|| None);
    let selected_hero_level = use_signal::<u32>(|| 1);
    let selected_from_research = use_signal::<bool>(|| false);
    let uproot_selection = use_signal::<bool>(|| false);
    let hotkey_assign_request = use_signal::<bool>(|| false);
    let tier_overrides = use_signal(TierSelection::default);
    let search_field = use_signal(SearchField::default);
    let collapsed_categories = use_signal::<HashSet<UnitKind>>(HashSet::new);
    let active_category = use_signal::<UnitKind>(|| UnitKind::Soldier);
    let show_abilityless_units = use_signal::<bool>(|| false);
    let expand_variants = use_signal::<bool>(|| false);
    let search_race_scope = use_signal(RaceSelection::default);
    let footer_hidden = use_signal::<bool>(|| false);
    let search_dialog_open = use_signal::<bool>(|| false);
    let editor_state = EditorState {
        selected_slot,
        selected_unit,
        selected_hero_level,
        selected_from_research,
        uproot_selection,
        hotkey_assign_request,
        tier_overrides,
        search_field,
        collapsed_categories,
        active_category,
        show_abilityless_units,
        expand_variants,
        search_race_scope,
        update_hotkeys_on_move,
        footer_hidden,
        search_dialog_open,
    };
    use_context_provider(|| editor_state);
    editor_state
}
