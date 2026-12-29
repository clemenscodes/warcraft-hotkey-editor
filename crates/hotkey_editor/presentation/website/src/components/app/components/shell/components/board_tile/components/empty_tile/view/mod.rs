use super::super::super::GridTileState;
use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct EmptyTileView {
    pub state: GridTileState,
    pub drag_hover: bool,
}

impl Layer for EmptyTileView {
    type Layer = PresentationLayer;
}

impl View for EmptyTileView {}
