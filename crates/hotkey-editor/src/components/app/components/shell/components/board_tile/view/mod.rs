use super::state::GridTileState;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;
use warcraft_core_grid::Column;
use warcraft_core_grid::Coordinate;
use warcraft_core_grid::Row;

#[derive(Props, Clone, PartialEq)]
pub struct BoardTileView {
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

impl Layer for BoardTileView {
    type Layer = PresentationLayer;
}

impl View for BoardTileView {}
