use crate::components::app::components::shell::components::collisions_page::components::body::components::sidebars::shared::collision_sidebar::components::collision_list_scroll::components::collision_list_track::components::collision_card::state::CollisionCardContent;
use domain_driven_design_core::view::View;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::layer::Layer;

#[derive(Clone, PartialEq)]
pub struct CollisionCardLeadingView {
    pub content: CollisionCardContent,
}

impl Layer for CollisionCardLeadingView {
    type Layer = PresentationLayer;
}

impl View for CollisionCardLeadingView {}
