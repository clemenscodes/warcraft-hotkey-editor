use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;
use warcraft_keybinds::CollisionSummary;

#[derive(Clone, PartialEq)]
pub struct CollisionsButtonView {
    pub summary: CollisionSummary,
    pub onclick: EventHandler<MouseEvent>,
}

impl Layer for CollisionsButtonView {
    type Layer = PresentationLayer;
}

impl View for CollisionsButtonView {}
