use super::components::collision_list_track::components::collision_card::CollisionCardData;
use super::view::CollisionListScrollView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct CollisionListScrollModel {
    pub cards: Vec<CollisionCardData>,
}

impl From<&CollisionListScrollView> for CollisionListScrollModel {
    fn from(view: &CollisionListScrollView) -> Self {
        let CollisionListScrollView { cards } = view.clone();
        Self { cards }
    }
}

impl Layer for CollisionListScrollModel {
    type Layer = PresentationLayer;
}

impl Model for CollisionListScrollModel {
    type View = CollisionListScrollView;
}
