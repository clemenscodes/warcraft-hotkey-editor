use crate::components::app::components::shell::components::editor_page::components::editor_workspace::components::race_theme::components::detail_view::components::detail_body::components::unit_detail_row::components::grid_editors::grid_editor::components::hotkey_badge::HotkeyBadgeState;
use crate::components::app::components::shell::components::board_tile::GridTileState;
use crate::components::app::components::shell::components::icons::IconAddress;
use dioxus::prelude::{Props};
use hotkey_editor_application::coordinate::Coordinate;
use hotkey_editor_application::hotkey::HotkeyToken;
use hotkey_editor_application::grid::tile::Tile;
use hotkey_editor_application::grid::tile::TileMark;
use domain_driven_design_application::view::View;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::layer::Layer;

#[derive(Props, Clone, PartialEq)]
pub struct TileFaceView {
    pub coordinate: Coordinate,
    #[props(default)]
    #[props(default)]
    pub icon: Option<String>,
    #[props(default)]
    #[props(default)]
    pub label: String,
    pub hotkey: HotkeyToken,
    #[props(default)]
    #[props(default)]
    pub badge_state: HotkeyBadgeState,
    #[props(default)]
    #[props(default)]
    pub state: GridTileState,
    #[props(default)]
    #[props(default)]
    pub drag_source_state: bool,
    #[props(default)]
    #[props(default)]
    pub drag_hover: bool,
}

impl From<&Tile> for TileFaceView {
    fn from(tile: &Tile) -> Self {
        let coordinate = tile.coordinate;
        let icon = tile
            .icon
            .as_ref()
            .map(IconAddress::parse_icon_path)
            .map(|address| address.to_string());
        let label = tile.name.to_string();
        let hotkey = tile.hotkey_token;
        let badge_state = if tile.has_mark(TileMark::HotkeyConflict) {
            HotkeyBadgeState::Conflict
        } else if tile.has_mark(TileMark::PassiveBadge) {
            HotkeyBadgeState::Passivity
        } else {
            HotkeyBadgeState::Standard
        };
        let state = if tile.slot_identity.is_none() {
            GridTileState::Vacancy
        } else if tile.has_mark(TileMark::Selection) {
            GridTileState::Selection
        } else if tile.has_command() {
            GridTileState::Command
        } else {
            GridTileState::Occupancy
        };
        Self {
            coordinate,
            icon,
            label,
            hotkey,
            badge_state,
            state,
            drag_source_state: false,
            drag_hover: false,
        }
    }
}

impl Layer for TileFaceView {
    type Layer = PresentationLayer;
}

impl View for TileFaceView {}
