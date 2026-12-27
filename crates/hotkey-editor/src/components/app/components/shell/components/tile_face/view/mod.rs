use crate::components::app::components::shell::components::editor_page::components::editor_workspace::components::race_theme::components::unit_detail::components::unit_detail_body::components::unit_detail_row::components::grid_editors::grid_editor::components::hotkey_badge::HotkeyBadgeState;
use crate::components::app::components::shell::components::grid_tile::GridTileState;
use crate::components::app::components::shell::components::icons::IconUrl;
use dioxus::prelude::{Props};
use warcraft_keybinds::{ColumnIndex, GridCoordinate, HotkeyToken, RenderedTile, RowIndex};
use domain_driven_design_core::view::View;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::layer::Layer;

#[derive(Props, Clone, PartialEq)]
pub struct TileFaceView {
    #[props(default = GridCoordinate::new(ColumnIndex::Zero, RowIndex::Zero))]
    pub coordinate: GridCoordinate,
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

impl From<&RenderedTile> for TileFaceView {
    fn from(tile: &RenderedTile) -> Self {
        let coordinate = tile.coordinate();
        let icon = tile
            .icon()
            .map(IconUrl::from_icon_path)
            .map(|url| url.to_string());
        let label = tile.display_name().to_string();
        let hotkey = tile.hotkey();
        let badge_state = if tile.is_conflict() {
            HotkeyBadgeState::Conflict
        } else if tile.is_passive() {
            HotkeyBadgeState::Passive
        } else {
            HotkeyBadgeState::Normal
        };
        let state = if tile.occupant().is_none() {
            GridTileState::Empty
        } else if tile.is_selected() {
            GridTileState::Selected
        } else if tile.is_command() {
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
