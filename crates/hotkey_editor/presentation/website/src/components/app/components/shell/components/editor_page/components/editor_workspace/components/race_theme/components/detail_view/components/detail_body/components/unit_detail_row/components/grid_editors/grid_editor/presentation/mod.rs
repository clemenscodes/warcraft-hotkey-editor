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

#[derive(Clone, PartialEq)]
pub(crate) struct GridEditorPresentation {
    pub(super) tiles: [EditorTile; GridLayout::CELL_COUNT],
    pub(super) visibility: bool,
    pub(super) heading: &'static str,
    pub(super) drag_follower: Signal<Option<DragFollower>>,
}

pub(crate) fn use_grid_editor(props: &GridEditorModel) -> GridEditorPresentation {
    let game_reference = use_game_reference();
    let configuration = &props.configuration;
    let loaded_keys = configuration.loaded_keys;
    let tier_overrides = configuration.tier_overrides;
    let grid_layout = configuration.grid_layout;
    let selected_slot = configuration.selected_slot;
    let selected_unit = configuration.selected_unit;
    let host_unit_identity = configuration.host_unit_identity;
    let research_selection = configuration.research_selection;
    let slot_identities = configuration.slot_identities.clone();
    let draggable_restriction: Rc<[SlotIdentity]> = Rc::from(
        configuration.draggable_restriction.as_slice(),
    );
    let behavior = props.behavior;
    let rendered_tiles = use_memo(use_reactive!(|slot_identities| {
        let file = loaded_keys.read();
        let tier_guard = tier_overrides.read();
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
        let grid_query = GridQuery::from((&*file, &*slot_identities, layout_snapshot))
            .set_grid_behavior(behavior)
            .set_selection(selection)
            .set_tier_selection(tier_guard.clone())
            .set_draggable_slots(&draggable_restriction);
        Grid::from((game_reference.read().catalog(), grid_query))
            .tiles()
            .to_vec()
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
