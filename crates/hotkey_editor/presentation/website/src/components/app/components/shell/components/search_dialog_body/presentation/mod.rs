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
    pub(super) input_handler: EventHandler<FormEvent>,
    pub(super) keydown_handler: EventHandler<KeyboardEvent>,
    pub(super) clear_handler: EventHandler<MouseEvent>,
    pub(super) groups: Vec<UnitGroup>,
    pub(super) panel_state: bool,
    pub(super) panel_mount_state: bool,
    pub(super) panel_departure_state: bool,
    pub(super) active_filter_count: usize,
    pub(super) toggle_panel_handler: EventHandler<MouseEvent>,
    pub(super) dismiss_panel_handler: EventHandler<MouseEvent>,
}

pub(super) fn use_search_dialog_body() -> SearchDialogBodyPresentation {
    let navigation = use_view_navigation();
    let catalog = use_unit_catalog();
    let search_query = navigation.search_query();
    let mut raw_query = use_signal(|| search_query.read().clone());
    let mut search_delay_generation: Signal<u32> = use_signal(|| 0);
    use_effect(move || {
        let commit_state = search_query.read().clone();
        if *raw_query.peek() != commit_state {
            raw_query.set(commit_state);
        }
    });
    let input_handler = EventHandler::new(move |event: FormEvent| {
        let value = event.value();
        raw_query.set(value.clone());
        let current_generation: u32 = *search_delay_generation.read();
        let next_generation = current_generation.wrapping_add(1);
        search_delay_generation.set(next_generation);
        spawn(async move {
            let delay = Duration::from_millis(150);
            gloo_timers::future::sleep(delay).await;
            let current_generation: u32 = *search_delay_generation.read();
            if current_generation == next_generation {
                navigation.set_search_query(value);
            }
        });
    });
    let clear_handler = EventHandler::new(move |_event: MouseEvent| {
        raw_query.set(String::new());
        navigation.set_search_query(String::new());
        let next_generation = search_delay_generation.peek().wrapping_add(1);
        search_delay_generation.set(next_generation);
    });
    let editor = use_editor_state();
    let mut selected_slot = editor.selected_slot();
    let mut active_category = editor.active_category();
    let listing = catalog.listing();
    let first_result = listing.maybe_first_entry();
    let groups = listing.groups().to_vec();
    let dismiss = use_search_dialog_dismiss();
    let keydown_handler = EventHandler::new(move |event: KeyboardEvent| {
        let key_text = event.key().to_string();
        match key_text.as_str() {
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
    let abilityless_visibility_signal = editor.abilityless_unit_visibility();
    let variant_expansion_signal = editor.variant_expansion();
    let scope = scope_signal.read().clone();
    let current_modes = *unit_modes_signal.read();
    let race_restriction = scope != RaceSelection::EveryRace;
    let mode_change = current_modes != ModeSelection::default();
    let plain_activity_visibility = *abilityless_visibility_signal.read();
    let tier_activity = *variant_expansion_signal.read();
    let active_flags = [
        race_restriction,
        mode_change,
        plain_activity_visibility,
        tier_activity,
    ];
    let active_filter_count = active_flags.iter().filter(|flag| **flag).count();
    let mut panel = use_exit_presence();
    let panel_presence = panel.presence();
    let panel_state = panel_presence.visibility();
    let panel_mount_state = panel_presence.mount_state();
    let panel_departure_state = panel_presence.departure_state();
    let toggle_panel_handler = EventHandler::new(move |_event: MouseEvent| {
        panel.toggle();
    });
    let dismiss_panel_handler = EventHandler::new(move |_event: MouseEvent| {
        panel.hide_element();
    });
    let search_value: ReadSignal<String> = raw_query.into();
    SearchDialogBodyPresentation {
        search_value,
        search_placeholder: "Search...",
        input_handler,
        keydown_handler,
        clear_handler,
        groups,
        panel_state,
        panel_mount_state,
        panel_departure_state,
        active_filter_count,
        toggle_panel_handler,
        dismiss_panel_handler,
    }
}
