use crate::components::app::components::shell::components::editor_page::components::editor_workspace::components::race_theme::components::detail_view::components::detail_body::components::unit_detail_row::components::grid_editors::grid_editor::components::hotkey_badge::HotkeyBadgeState;
use crate::components::app::components::shell::components::board_tile::GridTileState;
use crate::components::app::components::shell::components::icons::IconUrl;
use dioxus::prelude::{Props};
use warcraft_core_grid::Column;
use warcraft_core_grid::Coordinate;
use keybind_core_hotkey::HotkeyToken;
use keybind_application::grid::tile::Tile;
use keybind_application::grid::tile::TileMark;
use warcraft_core_grid::Row;
use domain_driven_design_core::view::View;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::layer::Layer;

#[derive(Props, Clone, PartialEq)]
pub struct TileFaceView {
    #[props(default = Coordinate::from((Column::LeftEdge, Row::Top)))]
    pub coordinate: Coordinate,
    #[props(default)]
    pub icon: Option<String>,
    #[props(default)]
    pub label: String,
    pub hotkey: HotkeyToken,
    #[props(default)]
    pub badge_state: HotkeyBadgeState,
    #[props(default)]
    pub state: GridTileState,
    #[props(default)]
    pub is_dragging_source: bool,
    #[props(default)]
    pub drag_hover: bool,
}

impl From<&Tile> for TileFaceView {
    fn from(tile: &Tile) -> Self {
        let coordinate = tile.coordinate();
        let icon = tile
            .maybe_icon()
            .map(IconUrl::from_icon_path)
            .map(|url| url.to_string());
        let label = tile.name().to_string();
        let hotkey = tile.hotkey_token();
        let badge_state = if tile.has_mark(TileMark::HotkeyConflict) {
            HotkeyBadgeState::Conflict
        } else if tile.has_mark(TileMark::PassiveBadge) {
            HotkeyBadgeState::Passive
        } else {
            HotkeyBadgeState::Normal
        };
        let state = if tile.maybe_slot().is_none() {
            GridTileState::Empty
        } else if tile.has_mark(TileMark::Selection) {
            GridTileState::Selected
        } else if tile.has_command() {
            GridTileState::Command
        } else {
            GridTileState::Filled
        };
        Self {
            coordinate,
            icon,
            label,
            hotkey,
            badge_state,
            state,
            is_dragging_source: false,
            drag_hover: false,
        }
    }
}

impl Layer for TileFaceView {
    type Layer = PresentationLayer;
}

impl View for TileFaceView {}
