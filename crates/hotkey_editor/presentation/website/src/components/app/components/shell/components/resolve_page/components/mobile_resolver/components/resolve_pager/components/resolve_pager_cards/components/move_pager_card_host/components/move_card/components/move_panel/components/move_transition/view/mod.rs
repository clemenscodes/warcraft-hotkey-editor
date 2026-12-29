use crate::components::app::components::shell::components::resolve_page::presentation::MiniGridPosition;
use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct MoveTransitionView {
    pub origin_positions: Vec<MiniGridPosition>,
    pub target_positions: Vec<MiniGridPosition>,
}

impl Layer for MoveTransitionView {
    type Layer = PresentationLayer;
}

impl View for MoveTransitionView {}
