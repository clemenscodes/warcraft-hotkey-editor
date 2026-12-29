use super::components::collision_card::CollisionCardData;
use super::view::CollisionListTrackView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct CollisionListTrackModel {
    pub cards: Vec<CollisionCardData>,
}

impl From<&CollisionListTrackView> for CollisionListTrackModel {
    fn from(view: &CollisionListTrackView) -> Self {
        let CollisionListTrackView { cards } = view.clone();
        Self { cards }
    }
}

impl Layer for CollisionListTrackModel {
    type Layer = PresentationLayer;
}

impl Model for CollisionListTrackModel {
    type View = CollisionListTrackView;
}
