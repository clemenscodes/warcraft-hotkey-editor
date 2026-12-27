use super::view::CollisionCardMetaView;
use crate::components::app::components::shell::components::collisions_page::components::body::components::sidebars::shared::collision_sidebar::components::collision_list_scroll::components::collision_list_track::components::collision_card::state::CollisionCardContent;
use dioxus::prelude::*;
use stack_domain_driven_design_core::model::Model;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::layer::Layer;

#[derive(Props, Clone, PartialEq)]
pub struct CollisionCardMetaModel {
    pub content: CollisionCardContent,
    pub count: usize,
}

impl From<&CollisionCardMetaView> for CollisionCardMetaModel {
    fn from(view: &CollisionCardMetaView) -> Self {
        let CollisionCardMetaView { content, count } = view.clone();
        Self { content, count }
    }
}

impl Layer for CollisionCardMetaModel {
    type Layer = PresentationLayer;
}

impl Model for CollisionCardMetaModel {
    type View = CollisionCardMetaView;
}
