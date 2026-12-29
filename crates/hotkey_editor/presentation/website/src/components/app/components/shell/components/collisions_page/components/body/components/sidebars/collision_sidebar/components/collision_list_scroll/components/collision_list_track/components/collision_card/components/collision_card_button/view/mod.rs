use crate::components::app::components::shell::components::collisions_page::components::body::components::sidebars::collision_sidebar::components::collision_list_scroll::components::collision_list_track::components::collision_card::state::CollisionCardContent;
use dioxus::prelude::{EventHandler, MouseEvent, Props};
use domain_driven_design_application::view::View;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::layer::Layer;

#[derive(Props, Clone, PartialEq)]
pub struct CollisionCardButtonView {
    pub selection_state: bool,
    pub click_handler: EventHandler<MouseEvent>,
    pub count: usize,
    pub content: CollisionCardContent,
}

impl Layer for CollisionCardButtonView {
    type Layer = PresentationLayer;
}

impl View for CollisionCardButtonView {}
