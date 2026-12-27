use crate::components::app::components::shell::components::collisions_page::components::body::ContentModel;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct ConflictPagerView {
    pub content: ContentModel,
}

impl Layer for ConflictPagerView {
    type Layer = PresentationLayer;
}

impl View for ConflictPagerView {}
