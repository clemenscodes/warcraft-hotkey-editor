use super::components::grid_editor_tile::EditorTile;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;
use keybind_core_layout::GridLayout;

#[derive(Props, Clone, PartialEq)]
pub struct EditorGridView {
    pub(crate) tiles: [EditorTile; GridLayout::CELL_COUNT],
}

impl Layer for EditorGridView {
    type Layer = PresentationLayer;
}

impl View for EditorGridView {}
