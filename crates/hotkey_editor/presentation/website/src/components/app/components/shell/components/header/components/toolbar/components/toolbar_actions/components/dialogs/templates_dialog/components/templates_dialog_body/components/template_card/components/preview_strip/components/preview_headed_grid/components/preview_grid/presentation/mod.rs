use crate::components::app::components::shell::components::editor_page::components::editor_workspace::components::race_theme::components::detail_view::components::detail_body::components::unit_detail_row::components::grid_editors::grid_editor::components::hotkey_badge::HotkeyBadgeState;
use crate::components::app::components::shell::components::board_tile::GridTileState;
use crate::components::app::components::shell::components::tile_face::TileFaceView;
use hotkey_editor_application::coordinate::Coordinate;
use hotkey_editor_application::hotkey::HotkeyToken;
use hotkey_editor_application::grid::tile::Tile;

pub(super) struct PreviewTile {
    pub(super) coordinate: Coordinate,
    pub(super) icon: Option<String>,
    pub(super) label: String,
    pub(super) hotkey: HotkeyToken,
    pub(super) badge_state: HotkeyBadgeState,
    pub(super) state: GridTileState,
}

impl From<&Tile> for PreviewTile {
    fn from(tile: &Tile) -> Self {
        let face = TileFaceView::from(tile);
        let TileFaceView {
            coordinate,
            icon,
            label,
            hotkey,
            badge_state,
            state,
            ..
        } = face;
        Self {
            coordinate,
            icon,
            label,
            hotkey,
            badge_state,
            state,
        }
    }
}
use super::model::PreviewGridModel;

pub(super) fn use_preview_grid(props: &PreviewGridModel) -> Vec<PreviewTile> {
    props.tiles.iter().map(PreviewTile::from).collect()
}
