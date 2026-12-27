use crate::components::app::components::shell::components::collisions_page::components::body::ContentModel;
use crate::components::app::components::shell::components::shared::breadcrumbs::BreadcrumbView;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct MobileCollisionsView {
    pub breadcrumbs: Vec<BreadcrumbView>,
    pub content: ContentModel,
}

impl Layer for MobileCollisionsView {
    type Layer = PresentationLayer;
}

impl View for MobileCollisionsView {}
