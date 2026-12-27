use super::view::PreviewHeadedGridView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use keybind_application::grid::tile::Tile;
use keybind_core_layout::GridLayout;

#[derive(Props, Clone, PartialEq)]
pub struct PreviewHeadedGridModel {
    pub heading: &'static str,
    pub tiles: [Tile; GridLayout::CELL_COUNT],
}

impl From<&PreviewHeadedGridView> for PreviewHeadedGridModel {
    fn from(view: &PreviewHeadedGridView) -> Self {
        let PreviewHeadedGridView { heading, tiles } = view.clone();
        Self { heading, tiles }
    }
}

impl Layer for PreviewHeadedGridModel {
    type Layer = PresentationLayer;
}

impl Model for PreviewHeadedGridModel {
    type View = PreviewHeadedGridView;
}
