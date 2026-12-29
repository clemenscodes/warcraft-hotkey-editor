use super::state::CollisionCardContent;
use super::view::CollisionCardView;
use dioxus::prelude::{EventHandler, MouseEvent};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct CollisionCardModel {
    pub selection_state: bool,
    pub click_handler: EventHandler<MouseEvent>,
    pub count: usize,
    pub content: CollisionCardContent,
}

impl From<&CollisionCardView> for CollisionCardModel {
    fn from(view: &CollisionCardView) -> Self {
        let CollisionCardView {
            selection_state,
            click_handler,
            count,
            content,
        } = view.clone();
        Self {
            selection_state,
            click_handler,
            count,
            content,
        }
    }
}

impl Layer for CollisionCardModel {
    type Layer = PresentationLayer;
}

impl Model for CollisionCardModel {
    type View = CollisionCardView;
}
