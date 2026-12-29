use super::model::MiniGridModel;
use crate::components::app::components::shell::components::board_tile::{
    BoardTileView, GridTileState,
};
use hotkey_editor_application::coordinate::Coordinate;
use hotkey_editor_application::grid::layout::GridLayout;

pub(super) fn grid(props: &MiniGridModel) -> [BoardTileView; GridLayout::CELL_COUNT] {
    let coordinate = Coordinate::default();
    let mut tile_list: Vec<BoardTileView> = Vec::with_capacity(GridLayout::CELL_COUNT);
    for grid_coordinate in GridLayout::resolve_coordinates() {
        let tooltip_position = props
            .tooltip_positions
            .iter()
            .find(|alignment| alignment.coordinate() == grid_coordinate);
        let icon = tooltip_position
            .and_then(|alignment| alignment.icon_address().map(str::to_owned));
        let state = if tooltip_position.is_some() {
            GridTileState::Occupancy
        } else {
            GridTileState::Vacancy
        };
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
