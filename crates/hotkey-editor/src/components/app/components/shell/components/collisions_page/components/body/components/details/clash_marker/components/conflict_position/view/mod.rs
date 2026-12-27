use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;
use warcraft_core_grid::Coordinate;

#[derive(Clone, PartialEq)]
pub struct ConflictPositionView {
    pub coordinate: Coordinate,
    pub is_top: bool,
}

impl Layer for ConflictPositionView {
    type Layer = PresentationLayer;
}

impl View for ConflictPositionView {}
