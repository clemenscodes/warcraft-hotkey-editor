use super::state::CollisionCardContent;
use super::view::CollisionCardView;
use dioxus::prelude::{EventHandler, MouseEvent, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct CollisionCardModel {
    pub selection_state: bool,
    pub onclick: EventHandler<MouseEvent>,
    pub count: usize,
    pub content: CollisionCardContent,
}

impl From<&CollisionCardView> for CollisionCardModel {
    fn from(view: &CollisionCardView) -> Self {
        let CollisionCardView {
            selection_state,
            onclick,
            count,
            content,
        } = view.clone();
        Self {
            selection_state,
            onclick,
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
