use dioxus::prelude::Props;
use super::components::collision_list_scroll::components::collision_list_track::components::collision_card::CollisionCardData;
use domain_driven_design_application::view::View;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::layer::Layer;

#[derive(Props, Clone, PartialEq)]
pub struct CollisionSidebarView {
    pub cards: Vec<CollisionCardData>,
}

impl Layer for CollisionSidebarView {
    type Layer = PresentationLayer;
}

impl View for CollisionSidebarView {}
