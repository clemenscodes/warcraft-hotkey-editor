use crate::components::app::components::shell::components::resolve_page::presentation::MiniGridPlacement;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct MiniGridView {
    pub tooltip_positions: Vec<MiniGridPlacement>,
}

impl Layer for MiniGridView {
    type Layer = PresentationLayer;
}

impl View for MiniGridView {}
