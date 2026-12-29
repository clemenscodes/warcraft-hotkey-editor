use super::state::GridTileState;
use super::view::BoardTileView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
use hotkey_editor_application::coordinate::Coordinate;

#[derive(Clone, PartialEq)]
pub struct BoardTileModel {
    pub coordinate: Coordinate,
    pub icon: Option<String>,
    pub label: String,
    pub state: GridTileState,
    pub drag_source_state: bool,
    pub drag_hover: bool,
}

impl From<&BoardTileView> for BoardTileModel {
    fn from(view: &BoardTileView) -> Self {
        let coordinate = view.coordinate;
        let icon = view.icon.clone();
        let label = view.label.clone();
        let state = view.state;
        let drag_source_state = view.drag_source_state;
        let drag_hover = view.drag_hover;
        Self {
            coordinate,
            icon,
            label,
            state,
            drag_source_state,
            drag_hover,
        }
    }
}

impl Layer for BoardTileModel {
    type Layer = PresentationLayer;
}

impl Model for BoardTileModel {
    type View = BoardTileView;
}
