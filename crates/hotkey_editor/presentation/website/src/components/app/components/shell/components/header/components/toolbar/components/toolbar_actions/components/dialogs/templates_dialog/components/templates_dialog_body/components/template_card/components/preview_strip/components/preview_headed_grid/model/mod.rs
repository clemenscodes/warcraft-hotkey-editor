use super::view::PreviewHeadedGridView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
use hotkey_editor_application::grid::layout::GridLayout;
use hotkey_editor_application::grid::tile::Tile;

#[derive(Clone, PartialEq)]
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
