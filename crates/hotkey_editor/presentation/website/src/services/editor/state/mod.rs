use dioxus::prelude::{ReadableExt, Signal};
use hotkey_editor_application::command_card::{GridRole, UnitGrids};
use hotkey_editor_application::grid::TierSelection;
use hotkey_editor_application::identity::ObjectIdentity;
use hotkey_editor_application::slot::SlotIdentity;
use hotkey_editor_application::unit::RaceSelection;
use hotkey_editor_application::unit::SearchField;
use hotkey_editor_application::unit::UnitKind;
use std::collections::HashSet;
use std::sync::Arc;

pub mod context;

#[derive(Clone, Copy, PartialEq)]
pub struct EditorState {
    selected_slot: Signal<Option<SlotIdentity>>,
    selected_unit: Signal<Option<ObjectIdentity>>,
    selected_hero_level: Signal<u32>,
    research_selection: Signal<bool>,
    uproot_selection: Signal<bool>,
    hotkey_assign_request: Signal<bool>,
    tier_overrides: Signal<TierSelection>,
    search_field: Signal<SearchField>,
    collapsed_categories: Signal<HashSet<UnitKind>>,
    active_category: Signal<UnitKind>,
    abilityless_unit_visibility: Signal<bool>,
    variant_expansion: Signal<bool>,
    search_race_scope: Signal<RaceSelection>,
    hotkey_update_state: Signal<bool>,
    footer_concealment: Signal<bool>,
    search_dialog_state: Signal<bool>,
}

impl EditorState {
    pub fn selected_slot(&self) -> Signal<Option<SlotIdentity>> {
        self.selected_slot
    }

    pub fn selected_unit(&self) -> Signal<Option<ObjectIdentity>> {
        self.selected_unit
    }

    pub fn selected_hero_level(&self) -> Signal<u32> {
        self.selected_hero_level
    }

    pub fn research_selection(&self) -> Signal<bool> {
        self.research_selection
    }

    pub fn selected_grid_role(&self) -> GridRole {
        if *self.uproot_selection.read() {
            GridRole::UprootedForm
        } else if *self.research_selection.read() {
            GridRole::HeroSkillTree
        } else {
            GridRole::MainCommand
        }
    }

    pub fn uproot_selection(&self) -> Signal<bool> {
        self.uproot_selection
    }

    pub fn hotkey_assign_request(&self) -> Signal<bool> {
        self.hotkey_assign_request
    }

    pub fn tier_overrides(&self) -> Signal<TierSelection> {
        self.tier_overrides
    }

    pub fn search_field(&self) -> Signal<SearchField> {
        self.search_field
    }

    pub fn collapsed_categories(&self) -> Signal<HashSet<UnitKind>> {
        self.collapsed_categories
    }

    pub fn active_category(&self) -> Signal<UnitKind> {
        self.active_category
    }

    pub fn abilityless_unit_visibility(&self) -> Signal<bool> {
        self.abilityless_unit_visibility
    }

    pub fn variant_expansion(&self) -> Signal<bool> {
        self.variant_expansion
    }

    pub fn search_race_scope(&self) -> Signal<RaceSelection> {
        self.search_race_scope
    }

    pub fn hotkey_update_state(&self) -> Signal<bool> {
        self.hotkey_update_state
    }

    pub fn footer_concealment(&self) -> Signal<bool> {
        self.footer_concealment
    }

    pub fn search_dialog_state(&self) -> Signal<bool> {
        self.search_dialog_state
    }
}

pub(crate) fn resolve_slots(
    unit_grids: &UnitGrids,
    grid_role: GridRole,
) -> Option<Arc<[SlotIdentity]>> {
    let mut command_grids = unit_grids.command_grids.iter();
    let command_grid = command_grids.find(|command_grid| command_grid.grid_role == grid_role);
    command_grid.map(|command_grid| Arc::from(command_grid.slot_identities.as_slice()))
}
