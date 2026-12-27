mod drag_state;
mod handlers;
mod mechanics;
mod render;

use super::components::captioned_editor_grid::components::editor_grid::components::grid_editor_tile::EditorTile;
use super::model::GridEditorModel;
use crate::services::drag_state::DragFollower;
use dioxus::prelude::{ReadableExt, Signal, use_memo, use_reactive};
use crate::services::game_reference::use_game_reference;
use keybind_application::grid::{Grid, SlotSelection};
use keybind_core_slot::CardContext;
use std::rc::Rc;
use keybind_core_layout::GridLayout;
use keybind_application::grid::GridQuery;
use keybind_core_slot::SlotIdentity;
use keybind_application::grid::tile::Tile;

#[derive(Clone, PartialEq)]
pub(crate) struct GridEditorPresentation {
    pub(super) tiles: [EditorTile; GridLayout::CELL_COUNT],
    pub(super) visible: bool,
    pub(super) heading: &'static str,
    pub(super) drag_follower: Signal<Option<DragFollower>>,
}

pub(crate) fn use_grid_editor(props: &GridEditorModel) -> GridEditorPresentation {
    let game_reference = use_game_reference();
    let config = &props.config;
    let loaded_keys = config.loaded_keys;
    let tier_overrides = config.tier_overrides;
    let grid_layout = config.grid_layout;
    let selected_slot = config.selected_slot;
    let selected_unit = config.selected_unit;
    let host_unit_id = config.host_unit_id;
    let selected_from_research = config.selected_from_research;
    let slot_ids = config.slot_ids.clone();
    let restrict_draggable_to: Rc<[SlotIdentity]> =
        Rc::from(config.restrict_draggable_to.as_slice());
    let behavior = props.behavior;
    let rendered_tiles = use_memo(use_reactive!(|slot_ids| {
        let read_guard = loaded_keys.read();
        let Some(file) = read_guard.as_ref() else {
            return Vec::<Tile>::new();
        };
        let tier_guard = tier_overrides.read();
        let layout_snapshot = *grid_layout.read();
        let selected_snapshot = if *selected_unit.read() == Some(host_unit_id) {
            *selected_slot.read()
        } else {
            None
        };
        let selected_research_snapshot = *selected_from_research.read();
        let card_context = if selected_research_snapshot {
            CardContext::ResearchMenu
        } else {
            CardContext::CommandCard
        };
        let selection = selected_snapshot
            .map(|slot_identity| SlotSelection::from((slot_identity, card_context)));
        let grid_query = GridQuery::from((file, &*slot_ids, layout_snapshot))
            .set_grid_behavior(behavior)
            .set_selection(selection)
            .set_tier_selection(tier_guard.clone())
            .set_draggable_slots(&restrict_draggable_to);
        Grid::from((game_reference.read().catalog(), grid_query))
            .tiles()
            .to_vec()
    }));
    let heading = config.heading;
    let drag_follower = config.drag_follower;
    let dragging_value = *config.dragging_slot.read();
    let visible = dragging_value
        .map(|detail| detail.grid_id() == heading)
        .unwrap_or(false);
    let tile = rendered_tiles.read().clone();
    let tiles = EditorTile::grid(props, tile);
    GridEditorPresentation {
        tiles,
        visible,
        heading,
        drag_follower,
    }
}
