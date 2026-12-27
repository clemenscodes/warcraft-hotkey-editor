use super::state::ConflictMarker;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct ConflictMarkerView {
    pub marker: ConflictMarker,
    pub is_top: bool,
}

impl Layer for ConflictMarkerView {
    type Layer = PresentationLayer;
}

impl View for ConflictMarkerView {}
