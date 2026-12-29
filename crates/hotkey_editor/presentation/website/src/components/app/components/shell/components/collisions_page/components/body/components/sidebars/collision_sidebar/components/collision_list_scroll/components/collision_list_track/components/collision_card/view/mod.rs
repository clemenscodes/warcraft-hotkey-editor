use super::state::CollisionCardContent;
use dioxus::prelude::{EventHandler, MouseEvent, Props};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct CollisionCardView {
    pub selection_state: bool,
    pub click_handler: EventHandler<MouseEvent>,
    pub count: usize,
    pub content: CollisionCardContent,
}

impl Layer for CollisionCardView {
    type Layer = PresentationLayer;
}

impl View for CollisionCardView {}
