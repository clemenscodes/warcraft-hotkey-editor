use super::components::layout_tile::LayoutTileView;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct LayoutGridView {
    pub cells: Vec<LayoutTileView>,
}

impl Layer for LayoutGridView {
    type Layer = PresentationLayer;
}

impl View for LayoutGridView {}
