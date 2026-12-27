use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;
use warcraft_keybinds::GridCoordinate;

#[derive(Clone, PartialEq)]
pub struct MiniGridSlotView {
    pub coordinate: GridCoordinate,
}

impl Layer for MiniGridSlotView {
    type Layer = PresentationLayer;
}

impl View for MiniGridSlotView {}
