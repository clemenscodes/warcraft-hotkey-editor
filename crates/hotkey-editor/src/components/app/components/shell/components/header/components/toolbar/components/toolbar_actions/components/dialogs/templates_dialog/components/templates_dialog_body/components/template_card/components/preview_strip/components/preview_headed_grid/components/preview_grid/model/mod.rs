use super::view::PreviewGridView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use keybind_application::grid::tile::Tile;
use keybind_core_layout::GridLayout;

#[derive(Props, Clone, PartialEq)]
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
