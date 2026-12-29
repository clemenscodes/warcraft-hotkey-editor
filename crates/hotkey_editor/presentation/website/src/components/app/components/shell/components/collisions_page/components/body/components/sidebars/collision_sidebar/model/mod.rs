use super::view::CollisionSidebarView;
use super::components::collision_list_scroll::components::collision_list_track::components::collision_card::CollisionCardData;
use domain_driven_design_application::model::Model;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::layer::Layer;

#[derive(Clone, PartialEq)]
pub struct CollisionSidebarModel {
    pub cards: Vec<CollisionCardData>,
}

impl From<&CollisionSidebarView> for CollisionSidebarModel {
    fn from(view: &CollisionSidebarView) -> Self {
        let CollisionSidebarView { cards } = view.clone();
        Self { cards }
    }
}

impl Layer for CollisionSidebarModel {
    type Layer = PresentationLayer;
}

impl Model for CollisionSidebarModel {
    type View = CollisionSidebarView;
}
