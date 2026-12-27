use super::state::GridTileState;
use super::view::BoardTileView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_core_grid::Column;
use warcraft_core_grid::Coordinate;
use warcraft_core_grid::Row;

#[derive(Props, Clone, PartialEq)]
pub struct BoardTileModel {
    #[props(default = Coordinate::from((Column::LeftEdge, Row::Top)))]
    pub coordinate: Coordinate,
    #[props(default)]
    pub icon: Option<String>,
    #[props(default)]
    pub label: String,
    #[props(default)]
    pub state: GridTileState,
    #[props(default)]
    pub is_dragging_source: bool,
    #[props(default)]
    pub drag_hover: bool,
}

impl From<&BoardTileView> for BoardTileModel {
    fn from(view: &BoardTileView) -> Self {
        let coordinate = view.coordinate;
        let icon = view.icon.clone();
        let label = view.label.clone();
        let state = view.state;
        let is_dragging_source = view.is_dragging_source;
        let drag_hover = view.drag_hover;
        Self {
            coordinate,
            icon,
            label,
            state,
            is_dragging_source,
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
