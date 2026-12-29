use super::view::CollisionPagerCardsView;
use crate::components::app::components::shell::components::collisions_page::components::body::ContentModel;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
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
