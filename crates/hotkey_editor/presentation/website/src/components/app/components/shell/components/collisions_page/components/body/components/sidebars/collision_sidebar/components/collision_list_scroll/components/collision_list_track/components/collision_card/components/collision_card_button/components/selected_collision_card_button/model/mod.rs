use super::view::SelectedCollisionCardButtonView;
use crate::components::app::components::shell::components::collisions_page::components::body::components::sidebars::collision_sidebar::components::collision_list_scroll::components::collision_list_track::components::collision_card::state::CollisionCardContent;
use dioxus::prelude::{EventHandler, MouseEvent};
use domain_driven_design_application::model::Model;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::layer::Layer;

#[derive(Clone, PartialEq)]
pub struct SelectedCollisionCardButtonModel {
    pub click_handler: EventHandler<MouseEvent>,
    pub count: usize,
    pub content: CollisionCardContent,
}

impl From<&SelectedCollisionCardButtonView> for SelectedCollisionCardButtonModel {
    fn from(view: &SelectedCollisionCardButtonView) -> Self {
        let SelectedCollisionCardButtonView {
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

impl Layer for SelectedCollisionCardButtonModel {
    type Layer = PresentationLayer;
}

impl Model for SelectedCollisionCardButtonModel {
    type View = SelectedCollisionCardButtonView;
}
