use super::view::MetadataCaptionView;
use crate::components::app::components::shell::components::collisions_page::components::body::components::sidebars::collision_sidebar::components::collision_list_scroll::components::collision_list_track::components::collision_card::state::CollisionCardContent;
use dioxus::prelude::{Props};
use domain_driven_design_core::model::Model;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::layer::Layer;

#[derive(Props, Clone, PartialEq)]
pub struct MetadataCaptionModel {
    pub content: CollisionCardContent,
    pub count: usize,
}

impl From<&MetadataCaptionView> for MetadataCaptionModel {
    fn from(view: &MetadataCaptionView) -> Self {
        let MetadataCaptionView { content, count } = view.clone();
        Self { content, count }
    }
}

impl Layer for MetadataCaptionModel {
    type Layer = PresentationLayer;
}

impl Model for MetadataCaptionModel {
    type View = MetadataCaptionView;
}
