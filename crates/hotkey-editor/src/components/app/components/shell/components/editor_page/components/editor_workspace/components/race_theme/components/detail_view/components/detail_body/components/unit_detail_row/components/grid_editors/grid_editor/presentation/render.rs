use crate::services::announcer::context::consume_announcer;
use crate::services::customkeys::service::CustomKeysService;
use dioxus::prelude::{Callback, EventHandler, ReadableExt, consume_context};
use std::ops::Range;

use keybind_application::grid::tile::{Tile, TileMark};
use keybind_core_hotkey::HotkeyToken;
use keybind_core_layout::GridLayout;
use warcraft_core_grid::Column;
use warcraft_core_grid::Coordinate;
use warcraft_core_grid::Row;

use crate::components::app::components::shell::components::board_tile::GridTileState;
use crate::components::app::components::shell::components::editor_page::components::editor_workspace::components::race_theme::components::detail_view::components::detail_body::components::unit_detail_row::components::grid_editors::grid_editor::components::captioned_editor_grid::components::editor_grid::components::grid_editor_tile::EditorTile;
use crate::components::app::components::shell::components::editor_page::components::editor_workspace::components::race_theme::components::detail_view::components::detail_body::components::unit_detail_row::components::grid_editors::grid_editor::components::hotkey_badge::HotkeyBadgeState;

use super::super::model::GridEditorModel;
use crate::services::drag_state::DragFollowerVisual;

use super::handlers::{
    ActivateHandlerArgs, MoveHandlerArgs, SelectHandlerArgs, activate_handler,
    drop_obstruction_callback, move_handler, select_handler,
};

use super::mechanics;

impl EditorTile {
    pub(crate) fn grid(
        props: &GridEditorModel,
        rendered_tiles: Vec<Tile>,
    ) -> [Self; GridLayout::CELL_COUNT] {
        let behavior = props.behavior;
        let config = &props.config;
        let announcer = consume_announcer();
        let grid_id = config.heading;
        let loaded_keys = config.loaded_keys;
        let grid_layout = config.grid_layout;
        let selected_slot = config.selected_slot;
        let selected_unit = config.selected_unit;
        let host_unit_id = config.host_unit_id;
        let selected_from_research = config.selected_from_research;
        let uproot_selection = config.uproot_selection;
        let update_hotkeys_on_move = config.update_hotkeys_on_move;
        let hotkey_assign_request = config.hotkey_assign_request;
        let prevent_swap_on_drop = config.prevent_swap_on_drop;
        let slot_ids = config.slot_ids.clone();
        let dragging_slot = config.dragging_slot;
        let drop_target_tile = config.drop_target_tile;
        let drag_follower = config.drag_follower;
        let select_args = SelectHandlerArgs {
            behavior,
            loaded_keys,
            selected_slot,
            selected_unit,
            host_unit_id,
            selected_from_research,
            uproot_selection,
            slot_ids: slot_ids.clone(),
        };
        let on_select = select_handler(select_args);
        let activate_args = ActivateHandlerArgs {
            behavior,
            loaded_keys,
            selected_slot,
            selected_unit,
            host_unit_id,
            selected_from_research,
            uproot_selection,
            hotkey_assign_request,
            slot_ids: slot_ids.clone(),
        };
        let on_activate = activate_handler(activate_args);
        let move_args = MoveHandlerArgs {
            behavior,
            loaded_keys,
            custom_keys_service: consume_context::<CustomKeysService>(),
            grid_layout,
            selected_slot,
            selected_unit,
            host_unit_id,
            update_hotkeys_on_move,
            prevent_swap_on_drop,
            slot_ids: slot_ids.clone(),
            announcer,
        };
        let on_move = move_handler(move_args);
        let on_drop_obstruction = drop_obstruction_callback(
            consume_context::<CustomKeysService>(),
            behavior,
            loaded_keys,
            slot_ids.clone(),
        );
        let dragging_value = *dragging_slot.read();
        let drop_target_value = *drop_target_tile.read();
        let dragging_source_coordinate = dragging_value
            .filter(|detail| detail.grid_id() == grid_id)
            .map(|detail| detail.coordinate());
        let drag_active_here = dragging_source_coordinate.is_some();
        let mut tile_props_list: Vec<Self> = Vec::with_capacity(rendered_tiles.len());
        for rendered_tile in rendered_tiles.iter() {
            let mut tile = Self::from(rendered_tile);
            let coordinate = tile.coordinate;
            let base_state = tile.state;
            let draggable = tile.draggable;
            let is_dragging_source = dragging_source_coordinate == Some(coordinate);
            let drag_hover = drag_active_here
                && drop_target_value
                    .map(|target| target.grid_id() == grid_id && target.coordinate() == coordinate)
                    .unwrap_or(false);
            let final_state = tile_state(
                base_state,
                coordinate,
                dragging_source_coordinate,
                on_drop_obstruction,
            );
            let visual = tile.icon.clone().map(|icon_source| {
                let label_text = tile.label.clone();
                let displayed_letter = tile.hotkey;
                let is_passive = rendered_tile.has_mark(TileMark::PassiveBadge);
                let is_command = rendered_tile.has_command();
                DragFollowerVisual::from((
                    icon_source,
                    label_text,
                    displayed_letter,
                    is_passive,
                    is_command,
                ))
            });
            let keydown = mechanics::keydown(on_select, coordinate);
            let pointer_down_args = mechanics::PointerDownArgs {
                draggable,
                dragging_slot,
                drop_target_tile,
                drag_follower,
                visual,
                grid_id,
                coordinate,
            };
            let pointer_down = mechanics::pointer_down(pointer_down_args);
            let pointer_move =
                mechanics::pointer_move(dragging_slot, drop_target_tile, drag_follower, grid_id);
            let pointer_up_args = mechanics::PointerUpArgs {
                dragging_slot,
                drop_target_tile,
                drag_follower,
                on_move,
                on_select,
                grid_id,
            };
            let pointer_up = mechanics::pointer_up(pointer_up_args);
            let pointer_cancel =
                mechanics::pointer_cancel(dragging_slot, drop_target_tile, drag_follower);
            let lost_pointer_capture =
                mechanics::lost_pointer_capture(dragging_slot, drop_target_tile, drag_follower);
            let click = mechanics::click(on_select, coordinate);
            let double_click = mechanics::double_click(on_activate, coordinate);
            tile.is_dragging_source = is_dragging_source;
            tile.drag_hover = drag_hover;
            tile.state = final_state;
            tile.onkeydown = EventHandler::new(keydown);
            tile.onpointerdown = EventHandler::new(pointer_down);
            tile.onpointermove = EventHandler::new(pointer_move);
            tile.onpointerup = EventHandler::new(pointer_up);
            tile.onpointercancel = EventHandler::new(pointer_cancel);
            tile.onlostpointercapture = EventHandler::new(lost_pointer_capture);
            tile.onclick = EventHandler::new(click);
            tile.ondoubleclick = EventHandler::new(double_click);
            tile_props_list.push(tile);
        }
        let tiles: [Self; GridLayout::CELL_COUNT] = tile_props_list
            .try_into()
            .unwrap_or_else(|_| std::array::from_fn(|_| placeholder_tile()));
        tiles
    }
}

fn placeholder_tile() -> EditorTile {
    let coordinate = Coordinate::from((Column::LeftEdge, Row::Top));
    EditorTile {
        coordinate,
        icon: None,
        label: String::new(),
        hotkey: HotkeyToken::EscapeKey,
        badge_state: HotkeyBadgeState::default(),
        state: GridTileState::default(),
        is_dragging_source: false,
        drag_hover: false,
        is_focusable: false,
        draggable: false,
        onkeydown: EventHandler::default(),
        onpointerdown: EventHandler::default(),
        onpointermove: EventHandler::default(),
        onpointerup: EventHandler::default(),
        onpointercancel: EventHandler::default(),
        onlostpointercapture: EventHandler::default(),
        onclick: EventHandler::default(),
        ondoubleclick: EventHandler::default(),
    }
}

fn tile_state(
    base_state: GridTileState,
    coordinate: Coordinate,
    dragging_source_coordinate: Option<Coordinate>,
    on_drop_obstruction: Callback<Range<Coordinate>, bool>,
) -> GridTileState {
    if base_state != GridTileState::Empty {
        return base_state;
    }
    let Some(source_coordinate) = dragging_source_coordinate else {
        return GridTileState::Empty;
    };
    let attempted_move = source_coordinate..coordinate;
    if on_drop_obstruction.call(attempted_move) {
        GridTileState::BlockedDropTarget
    } else {
        GridTileState::DropTarget
    }
}
