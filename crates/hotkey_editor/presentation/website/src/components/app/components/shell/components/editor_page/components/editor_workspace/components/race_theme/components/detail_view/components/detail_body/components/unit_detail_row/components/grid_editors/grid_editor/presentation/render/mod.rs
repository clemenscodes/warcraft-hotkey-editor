use crate::services::announcer::context::consume_announcer;
use crate::services::custom_keys::service::CustomKeysService;
use dioxus::prelude::{Callback, EventHandler, ReadableExt, consume_context};
use std::ops::Range;

use keybind_application::grid::tile::{Tile, TileMark};
use keybind_core_layout::GridLayout;
use warcraft_core_grid::Coordinate;

use crate::components::app::components::shell::components::board_tile::GridTileState;
use crate::components::app::components::shell::components::editor_page::components::editor_workspace::components::race_theme::components::detail_view::components::detail_body::components::unit_detail_row::components::grid_editors::grid_editor::components::captioned_editor_grid::components::editor_grid::components::grid_editor_tile::EditorTile;

use super::super::model::GridEditorModel;
use crate::services::drag_state::DragFollowerVisual;

use super::handlers::{
    ActivateHandlerArguments, MoveHandlerArguments, SelectHandlerArguments, activate_handler,
    compose_drop_obstruction_callback, compose_move_handler, select_handler,
};

use super::mechanics;

impl EditorTile {
    pub(crate) fn grid(
        props: &GridEditorModel,
        rendered_tiles: Vec<Tile>,
    ) -> [Self; GridLayout::CELL_COUNT] {
        let behavior = props.behavior;
        let configuration = &props.configuration;
        let announcer = consume_announcer();
        let grid_identity = configuration.heading;
        let loaded_keys = configuration.loaded_keys;
        let grid_layout = configuration.grid_layout;
        let selected_slot = configuration.selected_slot;
        let selected_unit = configuration.selected_unit;
        let host_unit_identity = configuration.host_unit_identity;
        let research_selection = configuration.research_selection;
        let uproot_selection = configuration.uproot_selection;
        let hotkey_update_state = configuration.hotkey_update_state;
        let hotkey_assign_request = configuration.hotkey_assign_request;
        let swap_restriction = configuration.swap_restriction;
        let slot_identities = configuration.slot_identities.clone();
        let dragging_slot = configuration.dragging_slot;
        let drop_target_tile = configuration.drop_target_tile;
        let drag_follower = configuration.drag_follower;
        let select_arguments = SelectHandlerArguments {
            behavior,
            loaded_keys,
            selected_slot,
            selected_unit,
            host_unit_identity,
            research_selection,
            uproot_selection,
            slot_identities: slot_identities.clone(),
        };
        let select_handler = select_handler(select_arguments);
        let activate_arguments = ActivateHandlerArguments {
            behavior,
            loaded_keys,
            selected_slot,
            selected_unit,
            host_unit_identity,
            research_selection,
            uproot_selection,
            hotkey_assign_request,
            slot_identities: slot_identities.clone(),
        };
        let activate_handler = activate_handler(activate_arguments);
        let move_arguments = MoveHandlerArguments {
            behavior,
            loaded_keys,
            custom_keys_service: consume_context::<CustomKeysService>(),
            grid_layout,
            selected_slot,
            selected_unit,
            host_unit_identity,
            hotkey_update_state,
            swap_restriction,
            slot_identities: slot_identities.clone(),
            announcer,
        };
        let move_handler = compose_move_handler(move_arguments);
        let obstruction_handler = compose_drop_obstruction_callback(
            consume_context::<CustomKeysService>(),
            behavior,
            loaded_keys,
            slot_identities.clone(),
        );
        let dragging_value = *dragging_slot.read();
        let drop_target_value = *drop_target_tile.read();
        let dragging_source_coordinate = dragging_value
            .filter(|detail| detail.grid_identity() == grid_identity)
            .map(|detail| detail.coordinate());
        let grid_drag_activity = dragging_source_coordinate.is_some();
        let mut tile_props_list: Vec<Self> = Vec::with_capacity(rendered_tiles.len());
        for rendered_tile in rendered_tiles.iter() {
            let mut tile = Self::from(rendered_tile);
            let coordinate = tile.coordinate;
            let base_state = tile.state;
            let drag_permission = tile.drag_permission;
            let drag_source_state = dragging_source_coordinate == Some(coordinate);
            let drag_hover = grid_drag_activity
                && drop_target_value
                    .map(|target| {
                        target.grid_identity() == grid_identity && target.coordinate() == coordinate
                    })
                    .unwrap_or(false);
            let final_state = resolve_tile_state(
                base_state,
                coordinate,
                dragging_source_coordinate,
                obstruction_handler,
            );
            let visual = tile.icon.clone().map(|icon_source| {
                let label_text = tile.label.clone();
                let displayed_letter = tile.hotkey;
                let passive_state = rendered_tile.has_mark(TileMark::PassiveBadge);
                let command_state = rendered_tile.has_command();
                DragFollowerVisual::from((
                    icon_source,
                    label_text,
                    displayed_letter,
                    passive_state,
                    command_state,
                ))
            });
            let key_press = mechanics::key_press(select_handler, coordinate);
            let pointer_down_arguments = mechanics::PointerDownArguments {
                drag_permission,
                dragging_slot,
                drop_target_tile,
                drag_follower,
                visual,
                grid_identity,
                coordinate,
            };
            let pointer_down = mechanics::compose_pointer_down(pointer_down_arguments);
            let pointer_move = mechanics::compose_pointer_move(
                dragging_slot,
                drop_target_tile,
                drag_follower,
                grid_identity,
            );
            let pointer_up_arguments = mechanics::PointerUpArguments {
                dragging_slot,
                drop_target_tile,
                drag_follower,
                move_handler,
                select_handler,
                grid_identity,
            };
            let pointer_up = mechanics::compose_pointer_up(pointer_up_arguments);
            let pointer_cancel = mechanics::compose_pointer_cancellation(
                dragging_slot,
                drop_target_tile,
                drag_follower,
            );
            let lost_pointer_capture = mechanics::lost_pointer_capture(
                dragging_slot,
                drop_target_tile,
                drag_follower,
            );
            let click = mechanics::compose_click(select_handler, coordinate);
            let double_click = mechanics::double_click(activate_handler, coordinate);
            tile.drag_source_state = drag_source_state;
            tile.drag_hover = drag_hover;
            tile.state = final_state;
            tile.key_press_handler = EventHandler::new(key_press);
            tile.pointer_down_handler = EventHandler::new(pointer_down);
            tile.pointer_move_handler = EventHandler::new(pointer_move);
            tile.pointer_up_handler = EventHandler::new(pointer_up);
            tile.pointer_cancellation_handler = EventHandler::new(pointer_cancel);
            tile.capture_loss_handler = EventHandler::new(lost_pointer_capture);
            tile.click_handler = EventHandler::new(click);
            tile.double_click_handler = EventHandler::new(double_click);
            tile_props_list.push(tile);
        }
        let mut tiles = tile_props_list.into_iter();
        std::array::from_fn(|_| tiles.next().expect("a grid has a tile for every cell"))
    }
}

fn resolve_tile_state(
    base_state: GridTileState,
    coordinate: Coordinate,
    dragging_source_coordinate: Option<Coordinate>,
    obstruction_handler: Callback<Range<Coordinate>, bool>,
) -> GridTileState {
    if base_state != GridTileState::Vacancy {
        return base_state;
    }
    let Some(source_coordinate) = dragging_source_coordinate else {
        return GridTileState::Vacancy;
    };
    let attempted_move = source_coordinate..coordinate;
    if obstruction_handler.call(attempted_move) {
        GridTileState::BlockedDropTarget
    } else {
        GridTileState::DropTarget
    }
}
