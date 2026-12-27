use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;
use warcraft_keybinds::GridCoordinate;

#[derive(Clone, PartialEq)]
pub struct IslandDetailHeaderView {
    pub coordinate: GridCoordinate,
    pub count: usize,
}

impl Layer for IslandDetailHeaderView {
    type Layer = PresentationLayer;
}

impl View for IslandDetailHeaderView {}
