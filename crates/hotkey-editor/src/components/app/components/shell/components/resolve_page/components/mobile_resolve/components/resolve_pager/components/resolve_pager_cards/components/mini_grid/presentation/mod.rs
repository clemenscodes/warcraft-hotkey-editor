use super::model::MiniGridModel;
use crate::components::app::components::shell::components::board_tile::{
    BoardTileView, GridTileState,
};
use keybind_core_layout::GridLayout;
use warcraft_core_grid::Coordinate;

pub(super) fn grid(props: &MiniGridModel) -> [BoardTileView; GridLayout::CELL_COUNT] {
    let coordinate = Coordinate::default();
    let mut tile_list: Vec<BoardTileView> = Vec::with_capacity(GridLayout::CELL_COUNT);
    for grid_coordinate in GridLayout::coordinates() {
        let tooltip_position = props
            .tooltip_positions
            .iter()
            .find(|alignment| alignment.coordinate() == grid_coordinate);
        let icon = tooltip_position.and_then(|alignment| alignment.icon_url().map(str::to_owned));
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
