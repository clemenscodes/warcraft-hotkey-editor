use crate::components::app::components::shell::components::breadcrumbs::Breadcrumb;
use crate::components::app::components::shell::components::collisions_page::components::body::ContentModel;
use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct MobileCollisionsView {
    pub breadcrumbs: Vec<Breadcrumb>,
    pub content: ContentModel,
}

impl Layer for MobileCollisionsView {
    type Layer = PresentationLayer;
}

impl View for MobileCollisionsView {}
