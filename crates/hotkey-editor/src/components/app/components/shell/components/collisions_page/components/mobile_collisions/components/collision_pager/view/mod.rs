use crate::components::app::components::shell::components::collisions_page::components::body::ContentModel;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct CollisionPagerView {
    pub content: ContentModel,
}

impl Layer for CollisionPagerView {
    type Layer = PresentationLayer;
}

impl View for CollisionPagerView {}
