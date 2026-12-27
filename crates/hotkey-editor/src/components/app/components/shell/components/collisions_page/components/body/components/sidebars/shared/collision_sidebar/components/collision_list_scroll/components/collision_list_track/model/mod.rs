use super::components::collision_card::CollisionCardData;
use super::view::CollisionListTrackView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct CollisionListTrackModel {
    pub cards: Vec<CollisionCardData>,
}

impl From<&CollisionListTrackView> for CollisionListTrackModel {
    fn from(view: &CollisionListTrackView) -> Self {
        let CollisionListTrackView { cards } = view.clone();
        Self { cards }
    }
}

impl Layer for CollisionListTrackModel {
    type Layer = PresentationLayer;
}

impl Model for CollisionListTrackModel {
    type View = CollisionListTrackView;
}
