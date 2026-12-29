use super::view::CollisionKindNavigationView;
use crate::components::app::components::shell::components::breadcrumbs::Breadcrumb;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct CollisionKindNavigationModel {
    pub breadcrumbs: Vec<Breadcrumb>,
}

impl From<&CollisionKindNavigationView> for CollisionKindNavigationModel {
    fn from(view: &CollisionKindNavigationView) -> Self {
        let CollisionKindNavigationView { breadcrumbs } = view.clone();
        Self { breadcrumbs }
    }
}

impl Layer for CollisionKindNavigationModel {
    type Layer = PresentationLayer;
}

impl Model for CollisionKindNavigationModel {
    type View = CollisionKindNavigationView;
}
