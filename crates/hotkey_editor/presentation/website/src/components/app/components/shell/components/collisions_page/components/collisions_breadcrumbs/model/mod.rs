use super::view::CollisionsBreadcrumbsView;
use crate::components::app::components::shell::components::breadcrumbs::Breadcrumb;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct CollisionsBreadcrumbsModel {
    pub breadcrumbs: Vec<Breadcrumb>,
}

impl From<&CollisionsBreadcrumbsView> for CollisionsBreadcrumbsModel {
    fn from(view: &CollisionsBreadcrumbsView) -> Self {
        let CollisionsBreadcrumbsView { breadcrumbs } = view.clone();
        Self { breadcrumbs }
    }
}

impl Layer for CollisionsBreadcrumbsModel {
    type Layer = PresentationLayer;
}

impl Model for CollisionsBreadcrumbsModel {
    type View = CollisionsBreadcrumbsView;
}
