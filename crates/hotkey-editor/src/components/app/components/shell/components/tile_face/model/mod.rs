use super::view::TileFaceView;
use crate::components::app::components::shell::components::editor_page::components::editor_workspace::components::race_theme::components::detail_view::components::detail_body::components::unit_detail_row::components::grid_editors::grid_editor::components::hotkey_badge::HotkeyBadgeState;
use crate::components::app::components::shell::components::board_tile::GridTileState;
use dioxus::prelude::{Props};
use warcraft_core_grid::Column;
use warcraft_core_grid::Coordinate;
use keybind_core_hotkey::HotkeyToken;
use warcraft_core_grid::Row;
use domain_driven_design_core::model::Model;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::layer::Layer;

#[derive(Props, Clone, PartialEq)]
pub struct TileFaceModel {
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

impl From<&TileFaceView> for TileFaceModel {
    fn from(view: &TileFaceView) -> Self {
        let coordinate = view.coordinate;
        let icon = view.icon.clone();
        let label = view.label.clone();
        let hotkey = view.hotkey;
        let badge_state = view.badge_state;
        let state = view.state;
        let is_dragging_source = view.is_dragging_source;
        let drag_hover = view.drag_hover;
        Self {
            coordinate,
            icon,
            label,
            hotkey,
            badge_state,
            state,
            is_dragging_source,
            drag_hover,
        }
    }
}

impl Layer for TileFaceModel {
    type Layer = PresentationLayer;
}

impl Model for TileFaceModel {
    type View = TileFaceView;
}
