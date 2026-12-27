use crate::components::app::components::shell::components::collisions_page::components::body::ContentModel;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct CollisionPagerCardsView {
    pub content: ContentModel,
}

impl Layer for CollisionPagerCardsView {
    type Layer = PresentationLayer;
}

impl View for CollisionPagerCardsView {}
