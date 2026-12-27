use super::components::layout_workspace::components::layout_grid::components::layout_tile::LayoutTileView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct GridLayoutEditorDialogContentView {
    pub cells: Vec<LayoutTileView>,
    pub toggle_checked: bool,
    pub on_toggle: EventHandler<FormEvent>,
}

impl Layer for GridLayoutEditorDialogContentView {
    type Layer = PresentationLayer;
}

impl View for GridLayoutEditorDialogContentView {}
