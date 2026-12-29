use super::model::MiniGridModel;
use crate::components::app::components::shell::components::board_tile::{
    BoardTileView, GridTileState,
};
use hotkey_editor_application::grid::layout::GridLayout;

pub(super) fn grid(props: &MiniGridModel) -> [BoardTileView; GridLayout::CELL_COUNT] {
    let coordinate = props.coordinate;
    let highlight_column = u8::from(coordinate.column());
    let highlight_row = u8::from(coordinate.row());
    let columns = GridLayout::COLUMN_COUNT;
    let highlight_index = usize::from(highlight_row) * columns + usize::from(highlight_column);
    let mut tile_list: Vec<BoardTileView> = Vec::with_capacity(GridLayout::CELL_COUNT);
    for index in 0..GridLayout::CELL_COUNT {
        let state = if index == highlight_index {
            GridTileState::HighlightState
        } else {
            GridTileState::Vacancy
        };
        let icon = None;
        let label = String::new();
        let tile = BoardTileView {
            coordinate,
            icon,
            label,
            state,
            drag_source_state: false,
            drag_hover: false,
        };
        tile_list.push(tile);
    }
    let mut tiles = tile_list.into_iter();
    std::array::from_fn(|_| tiles.next().expect("a grid has a tile for every cell"))
}
