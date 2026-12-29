use crate::components::app::components::shell::components::collisions_page::components::body::ContentModel;
use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct CollisionPagerCardsView {
    pub content: ContentModel,
}

impl Layer for CollisionPagerCardsView {
    type Layer = PresentationLayer;
}

impl View for CollisionPagerCardsView {}
