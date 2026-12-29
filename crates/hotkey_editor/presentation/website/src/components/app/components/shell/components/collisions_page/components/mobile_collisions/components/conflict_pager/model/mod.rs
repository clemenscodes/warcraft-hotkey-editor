use super::view::ConflictPagerView;
use crate::components::app::components::shell::components::collisions_page::components::body::ContentModel;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct ConflictPagerModel {
    pub content: ContentModel,
}

impl From<&ConflictPagerView> for ConflictPagerModel {
    fn from(view: &ConflictPagerView) -> Self {
        let ConflictPagerView { content } = view.clone();
        Self { content }
    }
}

impl Layer for ConflictPagerModel {
    type Layer = PresentationLayer;
}

impl Model for ConflictPagerModel {
    type View = ConflictPagerView;
}
