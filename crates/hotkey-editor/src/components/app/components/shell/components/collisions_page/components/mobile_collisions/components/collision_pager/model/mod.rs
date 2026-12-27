use super::view::CollisionPagerView;
use crate::components::app::components::shell::components::collisions_page::components::body::ContentModel;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct CollisionPagerModel {
    pub content: ContentModel,
}

impl From<&CollisionPagerView> for CollisionPagerModel {
    fn from(view: &CollisionPagerView) -> Self {
        let CollisionPagerView { content } = view.clone();
        Self { content }
    }
}

impl Layer for CollisionPagerModel {
    type Layer = PresentationLayer;
}

impl Model for CollisionPagerModel {
    type View = CollisionPagerView;
}
