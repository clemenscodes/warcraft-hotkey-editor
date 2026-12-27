use super::view::CollisionSidebarView;
use super::components::collision_list_scroll::components::collision_list_track::components::collision_card::CollisionCardData;
use dioxus::prelude::*;
use stack_domain_driven_design_core::model::Model;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::layer::Layer;

#[derive(Props, Clone, PartialEq)]
pub struct CollisionSidebarModel {
    pub cards: Vec<CollisionCardData>,
}

impl From<&CollisionSidebarView> for CollisionSidebarModel {
    fn from(view: &CollisionSidebarView) -> Self {
        let CollisionSidebarView { cards } = view.clone();
        Self { cards }
    }
}

impl Layer for CollisionSidebarModel {
    type Layer = PresentationLayer;
}

impl Model for CollisionSidebarModel {
    type View = CollisionSidebarView;
}
