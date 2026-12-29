mod drag_state;
mod handlers;
mod mechanics;
mod render;

use super::components::captioned_editor_grid::components::editor_grid::components::grid_editor_tile::EditorTile;
use super::model::GridEditorModel;
use crate::services::drag_state::DragFollower;
use dioxus::prelude::{ReadableExt, Signal, use_memo, use_reactive};
use crate::services::custom_keys::context::use_custom_keys_service;
use hotkey_editor_application::grid::SlotSelection;
use hotkey_editor_application::slot::CardContext;
use std::sync::Arc;
use hotkey_editor_application::grid::layout::GridLayout;
use hotkey_editor_application::custom_keys::query::GridQuery;
use hotkey_editor_application::slot::SlotIdentity;

#[derive(Clone, PartialEq)]
pub(crate) struct GridEditorPresentation {
    pub(super) tiles: [EditorTile; GridLayout::CELL_COUNT],
    pub(super) visibility: bool,
    pub(super) heading: &'static str,
    pub(super) drag_follower: Signal<Option<DragFollower>>,
}

pub(crate) fn use_grid_editor(props: &GridEditorModel) -> GridEditorPresentation {
    let custom_keys_service = use_custom_keys_service();
    let configuration = &props.configuration;
    let tier_overrides = configuration.tier_overrides;
    let grid_layout = configuration.grid_layout;
    let selected_slot = configuration.selected_slot;
    let selected_unit = configuration.selected_unit;
    let host_unit_identity = configuration.host_unit_identity;
    let research_selection = configuration.research_selection;
    let slot_identities = configuration.slot_identities.clone();
    let draggable_restriction: Arc<[SlotIdentity]> = Arc::from(
        configuration.draggable_restriction.as_slice(),
    );
    let behavior = props.behavior;
    let rendered_tiles = use_memo(use_reactive!(|slot_identities| {
        let layout_snapshot = *grid_layout.read();
        let selected_snapshot = if *selected_unit.read() == Some(host_unit_identity) {
            *selected_slot.read()
        } else {
            None
        };
        let selected_research_snapshot = *research_selection.read();
        let card_context = if selected_research_snapshot {
            CardContext::ResearchMenu
        } else {
            CardContext::CommandCard
        };
        let selection = selected_snapshot
            .map(|slot_identity| SlotSelection::from((slot_identity, card_context)));
        custom_keys_service.resolve_query(GridQuery {
            slot_identities,
            grid_layout: layout_snapshot,
            grid_behavior: behavior,
            selection,
            tier_selection: tier_overrides.read().clone(),
            draggable_slots: draggable_restriction.clone(),
        })
    }));
    let heading = configuration.heading;
    let drag_follower = configuration.drag_follower;
    let dragging_value = *configuration.dragging_slot.read();
    let visibility = dragging_value
        .map(|detail| detail.grid_identity() == heading)
        .unwrap_or(false);
    let tile = rendered_tiles.read().clone();
    let tiles = EditorTile::grid(props, tile);
    GridEditorPresentation {
        tiles,
        visibility,
        heading,
        drag_follower,
    }
}
