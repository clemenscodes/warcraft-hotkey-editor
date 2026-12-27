use super::super::super::GridTileState;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct EmptyTileView {
    pub state: GridTileState,
    pub is_drag_over: bool,
}

impl Layer for EmptyTileView {
    type Layer = PresentationLayer;
}

impl View for EmptyTileView {}
