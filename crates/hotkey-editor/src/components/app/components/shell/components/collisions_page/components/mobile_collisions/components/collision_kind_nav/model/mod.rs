use super::view::CollisionKindNavView;
use crate::components::app::components::shell::components::shared::breadcrumbs::BreadcrumbView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct CollisionKindNavModel {
    pub breadcrumbs: Vec<BreadcrumbView>,
}

impl From<&CollisionKindNavView> for CollisionKindNavModel {
    fn from(view: &CollisionKindNavView) -> Self {
        let CollisionKindNavView { breadcrumbs } = view.clone();
        Self { breadcrumbs }
    }
}

impl Layer for CollisionKindNavModel {
    type Layer = PresentationLayer;
}

impl Model for CollisionKindNavModel {
    type View = CollisionKindNavView;
}
