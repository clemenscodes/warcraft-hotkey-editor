use super::components::collision_list_track::components::collision_card::CollisionCardData;
use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct CollisionListScrollView {
    pub cards: Vec<CollisionCardData>,
}

impl Layer for CollisionListScrollView {
    type Layer = PresentationLayer;
}

impl View for CollisionListScrollView {}
