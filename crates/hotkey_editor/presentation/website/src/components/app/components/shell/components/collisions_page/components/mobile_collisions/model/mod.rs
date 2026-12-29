use super::view::MobileCollisionsView;
use crate::components::app::components::shell::components::breadcrumbs::Breadcrumb;
use crate::components::app::components::shell::components::collisions_page::components::body::ContentModel;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct MobileCollisionsModel {
    pub breadcrumbs: Vec<Breadcrumb>,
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
