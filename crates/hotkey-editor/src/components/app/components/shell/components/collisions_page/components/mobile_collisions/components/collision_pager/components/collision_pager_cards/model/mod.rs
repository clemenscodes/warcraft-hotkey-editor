use super::view::CollisionPagerCardsView;
use crate::components::app::components::shell::components::collisions_page::components::body::ContentModel;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct CollisionPagerCardsModel {
    pub content: ContentModel,
}

impl From<&CollisionPagerCardsView> for CollisionPagerCardsModel {
    fn from(view: &CollisionPagerCardsView) -> Self {
        let CollisionPagerCardsView { content } = view.clone();
        Self { content }
    }
}

impl Layer for CollisionPagerCardsModel {
    type Layer = PresentationLayer;
}

impl Model for CollisionPagerCardsModel {
    type View = CollisionPagerCardsView;
}
