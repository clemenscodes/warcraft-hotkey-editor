use super::view::MobileCollisionsView;
use crate::components::app::components::shell::components::collisions_page::components::body::ContentModel;
use crate::components::app::components::shell::components::shared::breadcrumbs::BreadcrumbView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct MobileCollisionsModel {
    pub breadcrumbs: Vec<BreadcrumbView>,
    pub content: ContentModel,
}

impl From<&MobileCollisionsView> for MobileCollisionsModel {
    fn from(view: &MobileCollisionsView) -> Self {
        let MobileCollisionsView {
            breadcrumbs,
            content,
        } = view.clone();
        Self {
            breadcrumbs,
            content,
        }
    }
}

impl Layer for MobileCollisionsModel {
    type Layer = PresentationLayer;
}

impl Model for MobileCollisionsModel {
    type View = MobileCollisionsView;
}
