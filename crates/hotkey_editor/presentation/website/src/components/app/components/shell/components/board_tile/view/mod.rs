use super::state::GridTileState;
use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;
use hotkey_editor_application::coordinate::Coordinate;

#[derive(Props, Clone, PartialEq)]
pub struct BoardTileView {
    pub coordinate: Coordinate,
    #[props(default)]
    #[props(default)]
    pub icon: Option<String>,
    #[props(default)]
    #[props(default)]
    pub label: String,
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

impl Layer for BoardTileView {
    type Layer = PresentationLayer;
}

impl View for BoardTileView {}
