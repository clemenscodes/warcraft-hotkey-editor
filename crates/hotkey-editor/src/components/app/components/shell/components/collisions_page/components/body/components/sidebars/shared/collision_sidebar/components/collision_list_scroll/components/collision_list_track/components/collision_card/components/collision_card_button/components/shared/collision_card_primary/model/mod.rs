use super::view::CollisionCardPrimaryView;
use crate::components::app::components::shell::components::collisions_page::components::body::components::sidebars::shared::collision_sidebar::components::collision_list_scroll::components::collision_list_track::components::collision_card::state::CollisionCardContent;
use dioxus::prelude::*;
use stack_domain_driven_design_core::model::Model;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::layer::Layer;

#[derive(Props, Clone, PartialEq)]
pub struct CollisionCardPrimaryModel {
    pub content: CollisionCardContent,
}

impl From<&CollisionCardPrimaryView> for CollisionCardPrimaryModel {
    fn from(view: &CollisionCardPrimaryView) -> Self {
        let CollisionCardPrimaryView { content } = view.clone();
        Self { content }
    }
}

impl Layer for CollisionCardPrimaryModel {
    type Layer = PresentationLayer;
}

impl Model for CollisionCardPrimaryModel {
    type View = CollisionCardPrimaryView;
}
