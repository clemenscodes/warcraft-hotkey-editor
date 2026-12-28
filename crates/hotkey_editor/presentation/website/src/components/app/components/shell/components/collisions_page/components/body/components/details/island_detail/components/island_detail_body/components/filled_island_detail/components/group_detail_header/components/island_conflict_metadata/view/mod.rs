use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;
use warcraft_core_grid::Coordinate;

#[derive(Props, Clone, PartialEq)]
pub struct IslandConflictMetadataView {
    pub coordinate: Coordinate,
    pub count: usize,
}

impl Layer for IslandConflictMetadataView {
    type Layer = PresentationLayer;
}

impl View for IslandConflictMetadataView {}
