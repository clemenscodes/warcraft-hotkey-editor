use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;
use warcraft_core_grid::Coordinate;

#[derive(Props, Clone, PartialEq)]
pub struct CoordinateView {
    pub coordinate: Coordinate,
}

impl Layer for CoordinateView {
    type Layer = PresentationLayer;
}

impl View for CoordinateView {}
