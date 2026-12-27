use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;
use warcraft_keybinds::GridCoordinate;

#[derive(Clone, PartialEq)]
pub struct IslandConflictMetaView {
    pub coordinate: GridCoordinate,
    pub count: usize,
}

impl Layer for IslandConflictMetaView {
    type Layer = PresentationLayer;
}

impl View for IslandConflictMetaView {}
