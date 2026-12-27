use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;
use warcraft_keybinds::GridCoordinate;

#[derive(Clone, PartialEq)]
pub struct InlineConflictPositionView {
    pub coordinate: GridCoordinate,
}

impl Layer for InlineConflictPositionView {
    type Layer = PresentationLayer;
}

impl View for InlineConflictPositionView {}
