use crate::components::app::components::shell::components::collisions_page::presentation::IslandView;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct PositionsContentView {
    pub islands: Vec<IslandView>,
}

impl Layer for PositionsContentView {
    type Layer = PresentationLayer;
}

impl View for PositionsContentView {}
