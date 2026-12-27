use super::components::layout_grid::components::layout_tile::LayoutTileView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct LayoutWorkspaceView {
    pub cells: Vec<LayoutTileView>,
    pub checked: bool,
    pub on_toggle: EventHandler<FormEvent>,
}

impl Layer for LayoutWorkspaceView {
    type Layer = PresentationLayer;
}

impl View for LayoutWorkspaceView {}
