use super::model::MiniGridModel;
use crate::components::app::components::shell::components::board_tile::{
    BoardTileView, GridTileState,
};
use warcraft_keybinds::{
    COMMAND_GRID_COLUMNS, COMMAND_GRID_ROWS, COMMAND_GRID_TILE_COUNT, GridCoordinate,
};

pub(super) fn grid(props: &MiniGridModel) -> [BoardTileView; COMMAND_GRID_TILE_COUNT] {
    let coordinate = GridCoordinate::default();
    let mut tile_list: Vec<BoardTileView> = Vec::with_capacity(COMMAND_GRID_TILE_COUNT);
    for grid_row in 0..COMMAND_GRID_ROWS {
        for grid_column in 0..COMMAND_GRID_COLUMNS {
            let tooltip_position = props.tooltip_positions.iter().find(|alignment| {
                let coordinate = alignment.coordinate();
                let placed_column = u8::from(coordinate.column());
                let placed_row = u8::from(coordinate.row());
                placed_column == grid_column && placed_row == grid_row
            });
            let icon =
                tooltip_position.and_then(|alignment| alignment.icon_url().map(str::to_owned));
            let state = if tooltip_position.is_some() {
                GridTileState::Filled
            } else {
                GridTileState::Empty
            };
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
