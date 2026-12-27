use super::components::collision_list_track::components::collision_card::CollisionCardData;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct CollisionListScrollView {
    pub cards: Vec<CollisionCardData>,
}

impl Layer for CollisionListScrollView {
    type Layer = PresentationLayer;
}

impl View for CollisionListScrollView {}
