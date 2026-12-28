use dioxus::prelude::{EventHandler, MouseEvent, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;
use keybind_core_collision::CollisionSummary;

#[derive(Props, Clone, PartialEq)]
pub struct CollisionsButtonView {
    pub summary: CollisionSummary,
    pub click_handler: EventHandler<MouseEvent>,
}

impl Layer for CollisionsButtonView {
    type Layer = PresentationLayer;
}

impl View for CollisionsButtonView {}
