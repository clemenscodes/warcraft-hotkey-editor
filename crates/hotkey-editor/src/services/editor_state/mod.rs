use dioxus::prelude::{ReadableExt, Signal};
use keybind_application::grid::TierSelection;
use keybind_core_command_card::{GridRole, UnitGrids};
use keybind_core_slot::SlotIdentity;
use std::collections::HashSet;
use std::rc::Rc;
use warcraft_application::unit::filter::RaceSelection;
use warcraft_application::unit::filter::search::SearchField;
use warcraft_core_identity::ObjectIdentity;
use warcraft_core_unit::UnitKind;

pub mod context;

#[derive(Clone, Copy, PartialEq)]
pub struct EditorState {
    selected_slot: Signal<Option<SlotIdentity>>,
    selected_unit: Signal<Option<ObjectIdentity>>,
    selected_hero_level: Signal<u32>,
    selected_from_research: Signal<bool>,
    uproot_selection: Signal<bool>,
    hotkey_assign_request: Signal<bool>,
    tier_overrides: Signal<TierSelection>,
    search_field: Signal<SearchField>,
    collapsed_categories: Signal<HashSet<UnitKind>>,
    active_category: Signal<UnitKind>,
    show_abilityless_units: Signal<bool>,
    expand_variants: Signal<bool>,
    search_race_scope: Signal<RaceSelection>,
    update_hotkeys_on_move: Signal<bool>,
    footer_hidden: Signal<bool>,
    search_dialog_open: Signal<bool>,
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

    pub fn selected_from_research(&self) -> Signal<bool> {
        self.selected_from_research
    }

    pub fn selected_grid_role(&self) -> GridRole {
        if *self.uproot_selection.read() {
            GridRole::UprootedForm
        } else if *self.selected_from_research.read() {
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

    pub fn show_abilityless_units(&self) -> Signal<bool> {
        self.show_abilityless_units
    }

    pub fn expand_variants(&self) -> Signal<bool> {
        self.expand_variants
    }

    pub fn search_race_scope(&self) -> Signal<RaceSelection> {
        self.search_race_scope
    }

    pub fn update_hotkeys_on_move(&self) -> Signal<bool> {
        self.update_hotkeys_on_move
    }

    pub fn footer_hidden(&self) -> Signal<bool> {
        self.footer_hidden
    }

    pub fn search_dialog_open(&self) -> Signal<bool> {
        self.search_dialog_open
    }
}

pub(crate) fn collect_slots(
    unit_grids: &UnitGrids,
    grid_role: GridRole,
) -> Option<Rc<[SlotIdentity]>> {
    let command_card = unit_grids.maybe_command_card(grid_role)?;
    Some(command_card.slot_identities().collect())
}
