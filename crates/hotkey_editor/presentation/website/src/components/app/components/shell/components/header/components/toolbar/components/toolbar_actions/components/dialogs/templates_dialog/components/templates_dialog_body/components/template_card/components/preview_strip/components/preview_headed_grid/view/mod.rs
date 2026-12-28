use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;
use keybind_application::grid::tile::Tile;
use keybind_core_layout::GridLayout;

#[derive(Props, Clone, PartialEq)]
pub struct PreviewHeadedGridView {
    pub heading: &'static str,
    pub tiles: [Tile; GridLayout::CELL_COUNT],
}

impl Layer for PreviewHeadedGridView {
    type Layer = PresentationLayer;
}

impl View for PreviewHeadedGridView {}
