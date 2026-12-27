use super::components::collision_card::CollisionCardData;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct CollisionListTrackView {
    pub cards: Vec<CollisionCardData>,
}

impl Layer for CollisionListTrackView {
    type Layer = PresentationLayer;
}

impl View for CollisionListTrackView {}
