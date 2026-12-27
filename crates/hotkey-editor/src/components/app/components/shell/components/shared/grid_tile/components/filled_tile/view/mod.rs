use super::super::super::GridTileState;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct FilledTileView {
    pub state: GridTileState,
    pub icon: Option<String>,
    pub label: String,
    pub is_dragging_source: bool,
    pub is_drag_over: bool,
}

impl Layer for FilledTileView {
    type Layer = PresentationLayer;
}

impl View for FilledTileView {}
