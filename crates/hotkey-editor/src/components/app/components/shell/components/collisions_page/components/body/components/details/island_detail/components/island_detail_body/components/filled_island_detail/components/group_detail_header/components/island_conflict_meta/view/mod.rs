use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;
use warcraft_core_grid::Coordinate;

#[derive(Clone, PartialEq)]
pub struct IslandConflictMetaView {
    pub coordinate: Coordinate,
    pub count: usize,
}

impl Layer for IslandConflictMetaView {
    type Layer = PresentationLayer;
}

impl View for IslandConflictMetaView {}
