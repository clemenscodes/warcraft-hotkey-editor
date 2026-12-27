use super::components::layout_tile::LayoutTileView;
use super::view::LayoutGridView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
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
