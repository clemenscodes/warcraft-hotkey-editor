use super::view::PreviewGridView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
use hotkey_editor_application::grid::layout::GridLayout;
use hotkey_editor_application::grid::tile::Tile;

#[derive(Clone, PartialEq)]
pub struct PreviewGridModel {
    pub tiles: [Tile; GridLayout::CELL_COUNT],
}

impl From<&PreviewGridView> for PreviewGridModel {
    fn from(view: &PreviewGridView) -> Self {
        let PreviewGridView { tiles } = view.clone();
        Self { tiles }
    }
}

impl Layer for PreviewGridModel {
    type Layer = PresentationLayer;
}

impl Model for PreviewGridModel {
    type View = PreviewGridView;
}
