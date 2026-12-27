use super::state::CollisionCardContent;
use dioxus::prelude::{EventHandler, MouseEvent};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct CollisionCardView {
    pub selection_state: bool,
    pub onclick: EventHandler<MouseEvent>,
    pub count: usize,
    pub content: CollisionCardContent,
}

impl Layer for CollisionCardView {
    type Layer = PresentationLayer;
}

impl View for CollisionCardView {}
