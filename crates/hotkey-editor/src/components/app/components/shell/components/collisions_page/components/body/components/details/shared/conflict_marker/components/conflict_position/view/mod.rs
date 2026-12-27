use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;
use warcraft_keybinds::GridCoordinate;

#[derive(Clone, PartialEq)]
pub struct ConflictPositionView {
    pub coordinate: GridCoordinate,
    pub is_top: bool,
}

impl Layer for ConflictPositionView {
    type Layer = PresentationLayer;
}

impl View for ConflictPositionView {}
