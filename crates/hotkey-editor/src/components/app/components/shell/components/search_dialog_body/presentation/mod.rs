use dioxus::prelude::{
    EventHandler, FormEvent, KeyboardEvent, MouseEvent, ReadSignal, ReadableExt, Signal,
    WritableExt, spawn, use_effect, use_signal,
};
use std::time::Duration;
use warcraft_application::unit::filter::RaceSelection;
use warcraft_application::unit::filter::mode_selection::ModeSelection;
use warcraft_application::unit::listing::UnitGroup;

use crate::components::app::components::shell::components::exit_presence::use_exit_presence;
use crate::services::editor_state::context::use_editor_state;
use crate::services::navigation::context::use_view_navigation;
use crate::services::search_dialog::context::use_search_dialog_dismiss;
use crate::services::unit_catalog::context::use_unit_catalog;

pub(super) struct SearchDialogBodyPresentation {
    pub(super) search_value: ReadSignal<String>,
    pub(super) search_placeholder: &'static str,
    pub(super) on_input: EventHandler<FormEvent>,
    pub(super) on_keydown: EventHandler<KeyboardEvent>,
    pub(super) on_clear: EventHandler<MouseEvent>,
    pub(super) groups: Vec<UnitGroup>,
    pub(super) panel_open: bool,
    pub(super) panel_mount_state: bool,
    pub(super) panel_departure_state: bool,
    pub(super) active_filter_count: usize,
    pub(super) on_toggle_panel: EventHandler<MouseEvent>,
    pub(super) on_dismiss_panel: EventHandler<MouseEvent>,
}

pub(super) fn use_search_dialog_body() -> SearchDialogBodyPresentation {
    let navigation = use_view_navigation();
    let catalog = use_unit_catalog();
    let search_query = navigation.search_query();
    let mut raw_query = use_signal(|| search_query.read().clone());
    let mut debounce_generation: Signal<u32> = use_signal(|| 0);
    use_effect(move || {
        let commit_state = search_query.read().clone();
        if *raw_query.peek() != commit_state {
            raw_query.set(commit_state);
        }
    });
    let on_input = EventHandler::new(move |event: FormEvent| {
        let value = event.value();
        raw_query.set(value.clone());
        let current_generation: u32 = *debounce_generation.read();
        let next_generation = current_generation.wrapping_add(1);
        debounce_generation.set(next_generation);
        spawn(async move {
            let delay = Duration::from_millis(150);
            gloo_timers::future::sleep(delay).await;
            let generation_now: u32 = *debounce_generation.read();
            if generation_now == next_generation {
                navigation.set_search_query(value);
            }
        });
    });
    let on_clear = EventHandler::new(move |_event: MouseEvent| {
        raw_query.set(String::new());
        navigation.set_search_query(String::new());
        let next_generation = debounce_generation.peek().wrapping_add(1);
        debounce_generation.set(next_generation);
    });
    let editor = use_editor_state();
    let mut selected_slot = editor.selected_slot();
    let mut active_category = editor.active_category();
    let listing = catalog.listing();
    let first_result = listing.maybe_first_entry();
    let groups = listing.groups().to_vec();
    let dismiss = use_search_dialog_dismiss();
    let on_keydown = EventHandler::new(move |event: KeyboardEvent| {
        let key_string = event.key().to_string();
        match key_string.as_str() {
            "Escape" => {
                navigation.set_search_query(String::new());
            }
            "Enter" => {
                if let Some(entry) = first_result.as_ref() {
                    navigation.open_unit(entry.identity());
                    selected_slot.set(None);
                    active_category.set(entry.kind());
                    if let Some(dismiss) = dismiss {
                        dismiss.dismiss();
                    }
                }
            }
            _ => {}
        }
    });
    let scope_signal = editor.search_race_scope();
    let unit_modes_signal = navigation.unit_modes();
    let show_abilityless_signal = editor.show_abilityless_units();
    let expand_variants_signal = editor.expand_variants();
    let scope = scope_signal.read().clone();
    let current_modes = *unit_modes_signal.read();
    let race_restriction = scope != RaceSelection::EveryRace;
    let mode_change = current_modes != ModeSelection::default();
    let show_plain_active = *show_abilityless_signal.read();
    let all_tiers_active = *expand_variants_signal.read();
    let active_flags = [
        race_restriction,
        mode_change,
        show_plain_active,
        all_tiers_active,
    ];
    let active_filter_count = active_flags.iter().filter(|flag| **flag).count();
    let mut panel = use_exit_presence();
    let panel_presence = panel.presence();
    let panel_open = panel_presence.is_shown();
    let panel_mount_state = panel_presence.mount_state();
    let panel_departure_state = panel_presence.departure_state();
    let on_toggle_panel = EventHandler::new(move |_event: MouseEvent| {
        panel.toggle();
    });
    let on_dismiss_panel = EventHandler::new(move |_event: MouseEvent| {
        panel.close();
    });
    let search_value: ReadSignal<String> = raw_query.into();
    SearchDialogBodyPresentation {
        search_value,
        search_placeholder: "Search...",
        on_input,
        on_keydown,
        on_clear,
        groups,
        panel_open,
        panel_mount_state,
        panel_departure_state,
        active_filter_count,
        on_toggle_panel,
        on_dismiss_panel,
    }
}
