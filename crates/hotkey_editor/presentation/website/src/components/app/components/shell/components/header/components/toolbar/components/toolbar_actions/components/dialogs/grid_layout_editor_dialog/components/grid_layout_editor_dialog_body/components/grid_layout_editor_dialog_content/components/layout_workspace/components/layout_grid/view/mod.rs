use super::components::layout_tile::LayoutTileView;
use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct LayoutGridView {
    pub cells: Vec<LayoutTileView>,
}

impl Layer for LayoutGridView {
    type Layer = PresentationLayer;
}

impl View for LayoutGridView {}
