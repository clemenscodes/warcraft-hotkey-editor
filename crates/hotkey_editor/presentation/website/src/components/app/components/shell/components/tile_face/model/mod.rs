use super::view::TileFaceView;
use crate::components::app::components::shell::components::editor_page::components::editor_workspace::components::race_theme::components::detail_view::components::detail_body::components::unit_detail_row::components::grid_editors::grid_editor::components::hotkey_badge::HotkeyBadgeState;
use crate::components::app::components::shell::components::board_tile::GridTileState;
use hotkey_editor_application::coordinate::Coordinate;
use hotkey_editor_application::hotkey::HotkeyToken;
use domain_driven_design_application::model::Model;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::layer::Layer;

#[derive(Clone, PartialEq)]
pub struct TileFaceModel {
    pub coordinate: Coordinate,
    pub icon: Option<String>,
    pub label: String,
    pub hotkey: HotkeyToken,
    pub badge_state: HotkeyBadgeState,
    pub state: GridTileState,
    pub drag_source_state: bool,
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
        let drag_source_state = view.drag_source_state;
        let drag_hover = view.drag_hover;
        Self {
            coordinate,
            icon,
            label,
            hotkey,
            badge_state,
            state,
            drag_source_state,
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
