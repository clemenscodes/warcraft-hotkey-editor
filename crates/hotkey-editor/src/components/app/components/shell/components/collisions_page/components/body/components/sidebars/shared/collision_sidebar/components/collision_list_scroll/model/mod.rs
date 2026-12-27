use super::components::collision_list_track::components::collision_card::CollisionCardData;
use super::view::CollisionListScrollView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct CollisionListScrollModel {
    pub cards: Vec<CollisionCardData>,
}

impl From<&CollisionListScrollView> for CollisionListScrollModel {
    fn from(view: &CollisionListScrollView) -> Self {
        let CollisionListScrollView { cards } = view.clone();
        Self { cards }
    }
}

impl Layer for CollisionListScrollModel {
    type Layer = PresentationLayer;
}

impl Model for CollisionListScrollModel {
    type View = CollisionListScrollView;
}
