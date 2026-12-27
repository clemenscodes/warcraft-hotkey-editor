use crate::components::app::components::shell::components::collisions_page::components::body::components::sidebars::shared::collision_sidebar::components::collision_list_scroll::components::collision_list_track::components::collision_card::state::CollisionCardContent;
use stack_domain_driven_design_core::view::View;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::layer::Layer;

#[derive(Clone, PartialEq)]
pub struct CollisionCardMetaView {
    pub content: CollisionCardContent,
    pub count: usize,
}

impl Layer for CollisionCardMetaView {
    type Layer = PresentationLayer;
}

impl View for CollisionCardMetaView {}
