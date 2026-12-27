use super::model::MiniGridModel;
use crate::components::app::components::shell::components::board_tile::{
    BoardTileView, GridTileState,
};
use warcraft_keybinds::{COMMAND_GRID_COLUMNS, COMMAND_GRID_TILE_COUNT};

pub(super) fn grid(props: &MiniGridModel) -> [BoardTileView; COMMAND_GRID_TILE_COUNT] {
    let coordinate = props.coordinate;
    let highlight_column = u8::from(coordinate.column());
    let highlight_row = u8::from(coordinate.row());
    let columns = usize::from(COMMAND_GRID_COLUMNS);
    let highlight_index = usize::from(highlight_row) * columns + usize::from(highlight_column);
    let mut tile_list: Vec<BoardTileView> = Vec::with_capacity(COMMAND_GRID_TILE_COUNT);
    for index in 0..COMMAND_GRID_TILE_COUNT {
        let state = if index == highlight_index {
            GridTileState::Highlighted
        } else {
            GridTileState::Empty
        };
        let icon = None;
        let label = String::new();
        let tile = BoardTileView {
            coordinate,
            icon,
            label,
            state,
            is_dragging_source: false,
            drag_hover: false,
        };
        tile_list.push(tile);
    }
    let tiles: [BoardTileView; COMMAND_GRID_TILE_COUNT] =
        tile_list
            .try_into()
            .unwrap_or_else(|list: Vec<BoardTileView>| {
                panic!(
                    "mini grid must render exactly {COMMAND_GRID_TILE_COUNT} tiles, got {}",
                    list.len(),
                )
            });
    tiles
}
