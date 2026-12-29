use super::view::IdleCollisionCardButtonView;
use crate::components::app::components::shell::components::collisions_page::components::body::components::sidebars::collision_sidebar::components::collision_list_scroll::components::collision_list_track::components::collision_card::state::CollisionCardContent;
use dioxus::prelude::{EventHandler, MouseEvent};
use domain_driven_design_application::model::Model;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::layer::Layer;

#[derive(Clone, PartialEq)]
pub struct IdleCollisionCardButtonModel {
    pub click_handler: EventHandler<MouseEvent>,
    pub count: usize,
    pub content: CollisionCardContent,
}

impl From<&IdleCollisionCardButtonView> for IdleCollisionCardButtonModel {
    fn from(view: &IdleCollisionCardButtonView) -> Self {
        let IdleCollisionCardButtonView {
            click_handler,
            count,
            content,
        } = view.clone();
        Self {
            click_handler,
            count,
            content,
        }
    }
}

impl Layer for IdleCollisionCardButtonModel {
    type Layer = PresentationLayer;
}

impl Model for IdleCollisionCardButtonModel {
    type View = IdleCollisionCardButtonView;
}
