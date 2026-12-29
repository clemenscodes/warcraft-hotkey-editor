use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;
use hotkey_editor_application::grid::layout::GridLayout;
use hotkey_editor_application::grid::tile::Tile;

#[derive(Props, Clone, PartialEq)]
pub struct PreviewHeadedGridView {
    pub heading: &'static str,
    pub tiles: [Tile; GridLayout::CELL_COUNT],
}

impl Layer for PreviewHeadedGridView {
    type Layer = PresentationLayer;
}

impl View for PreviewHeadedGridView {}
