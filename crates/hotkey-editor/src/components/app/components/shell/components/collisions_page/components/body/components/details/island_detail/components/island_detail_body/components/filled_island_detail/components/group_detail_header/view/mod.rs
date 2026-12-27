use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;
use warcraft_keybinds::GridCoordinate;

#[derive(Clone, PartialEq)]
pub struct GroupDetailHeaderView {
    pub coordinate: GridCoordinate,
    pub count: usize,
}

impl Layer for GroupDetailHeaderView {
    type Layer = PresentationLayer;
}

impl View for GroupDetailHeaderView {}
