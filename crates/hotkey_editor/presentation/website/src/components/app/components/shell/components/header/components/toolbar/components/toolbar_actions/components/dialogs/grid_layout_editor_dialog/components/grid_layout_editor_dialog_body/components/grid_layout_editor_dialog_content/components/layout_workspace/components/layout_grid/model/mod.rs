use super::components::layout_tile::LayoutTileView;
use super::view::LayoutGridView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct LayoutGridModel {
    pub cells: Vec<LayoutTileView>,
}

impl From<&LayoutGridView> for LayoutGridModel {
    fn from(view: &LayoutGridView) -> Self {
        let LayoutGridView { cells } = view.clone();
        Self { cells }
    }
}

impl Layer for LayoutGridModel {
    type Layer = PresentationLayer;
}

impl Model for LayoutGridModel {
    type View = LayoutGridView;
}
