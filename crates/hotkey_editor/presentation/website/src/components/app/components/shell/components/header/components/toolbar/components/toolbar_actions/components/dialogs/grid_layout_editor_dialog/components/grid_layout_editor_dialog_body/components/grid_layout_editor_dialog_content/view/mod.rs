use super::components::layout_workspace::components::layout_grid::components::layout_tile::LayoutTileView;
use dioxus::prelude::{EventHandler, FormEvent, Props};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct GridLayoutEditorDialogContentView {
    pub cells: Vec<LayoutTileView>,
    pub toggle_state: bool,
    pub toggle_handler: EventHandler<FormEvent>,
}

impl Layer for GridLayoutEditorDialogContentView {
    type Layer = PresentationLayer;
}

impl View for GridLayoutEditorDialogContentView {}
