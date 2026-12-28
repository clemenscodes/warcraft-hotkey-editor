use super::components::collision_card::CollisionCardData;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct CollisionListTrackView {
    pub cards: Vec<CollisionCardData>,
}

impl Layer for CollisionListTrackView {
    type Layer = PresentationLayer;
}

impl View for CollisionListTrackView {}
