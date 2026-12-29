use super::view::CollisionCardButtonView;
use crate::components::app::components::shell::components::collisions_page::components::body::components::sidebars::collision_sidebar::components::collision_list_scroll::components::collision_list_track::components::collision_card::state::CollisionCardContent;
use dioxus::prelude::{EventHandler, MouseEvent};
use domain_driven_design_application::model::Model;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::layer::Layer;

#[derive(Clone, PartialEq)]
pub struct CollisionCardButtonModel {
    pub selection_state: bool,
    pub click_handler: EventHandler<MouseEvent>,
    pub count: usize,
    pub content: CollisionCardContent,
}

impl From<&CollisionCardButtonView> for CollisionCardButtonModel {
    fn from(view: &CollisionCardButtonView) -> Self {
        let CollisionCardButtonView {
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

impl Layer for CollisionCardButtonModel {
    type Layer = PresentationLayer;
}

impl Model for CollisionCardButtonModel {
    type View = CollisionCardButtonView;
}
