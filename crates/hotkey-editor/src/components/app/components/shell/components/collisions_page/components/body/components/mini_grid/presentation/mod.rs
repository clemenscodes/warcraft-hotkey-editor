use super::model::MiniGridModel;
use crate::components::app::components::shell::components::board_tile::{
    BoardTileView, GridTileState,
};
use keybind_core_layout::GridLayout;

pub(super) fn grid(props: &MiniGridModel) -> [BoardTileView; GridLayout::CELL_COUNT] {
    let coordinate = props.coordinate;
    let highlight_column = u8::from(coordinate.column());
    let highlight_row = u8::from(coordinate.row());
    let columns = GridLayout::COLUMN_COUNT;
    let highlight_index = usize::from(highlight_row) * columns + usize::from(highlight_column);
    let mut tile_list: Vec<BoardTileView> = Vec::with_capacity(GridLayout::CELL_COUNT);
    for index in 0..GridLayout::CELL_COUNT {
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
    let tiles: [BoardTileView; GridLayout::CELL_COUNT] =
        tile_list
            .try_into()
            .unwrap_or_else(|list: Vec<BoardTileView>| {
                panic!(
                    "mini grid must render exactly {} tiles, got {}",
                    GridLayout::CELL_COUNT,
                    list.len(),
                )
            });
    tiles
}
