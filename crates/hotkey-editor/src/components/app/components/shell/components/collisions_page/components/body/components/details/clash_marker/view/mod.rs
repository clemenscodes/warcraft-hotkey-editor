use super::state::ClashMarker;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct ClashMarkerView {
    pub marker: ClashMarker,
    pub is_top: bool,
}

impl Layer for ClashMarkerView {
    type Layer = PresentationLayer;
}

impl View for ClashMarkerView {}
