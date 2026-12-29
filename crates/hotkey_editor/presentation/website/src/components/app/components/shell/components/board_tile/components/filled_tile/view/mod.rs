use super::super::super::GridTileState;
use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct FilledTileView {
    pub state: GridTileState,
    pub icon: Option<String>,
    pub label: String,
    pub drag_source_state: bool,
    pub drag_hover: bool,
}

impl Layer for FilledTileView {
    type Layer = PresentationLayer;
}

impl View for FilledTileView {}
