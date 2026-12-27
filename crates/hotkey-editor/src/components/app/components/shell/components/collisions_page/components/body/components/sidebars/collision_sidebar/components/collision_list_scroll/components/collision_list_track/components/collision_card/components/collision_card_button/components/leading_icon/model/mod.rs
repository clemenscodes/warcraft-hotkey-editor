use super::view::LeadingIconView;
use crate::components::app::components::shell::components::collisions_page::components::body::components::sidebars::collision_sidebar::components::collision_list_scroll::components::collision_list_track::components::collision_card::state::CollisionCardContent;
use dioxus::prelude::{Props};
use domain_driven_design_core::model::Model;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::layer::Layer;

#[derive(Props, Clone, PartialEq)]
pub struct LeadingIconModel {
    pub content: CollisionCardContent,
}

impl From<&LeadingIconView> for LeadingIconModel {
    fn from(view: &LeadingIconView) -> Self {
        let LeadingIconView { content } = view.clone();
        Self { content }
    }
}

impl Layer for LeadingIconModel {
    type Layer = PresentationLayer;
}

impl Model for LeadingIconModel {
    type View = LeadingIconView;
}
