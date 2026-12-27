use super::view::CollisionsBreadcrumbsView;
use crate::components::app::components::shell::components::shared::breadcrumbs::BreadcrumbView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct CollisionsBreadcrumbsModel {
    pub breadcrumbs: Vec<BreadcrumbView>,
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

impl ddd::Layered for CollisionsBreadcrumbsModel {
    type Layer = ddd::PresentationLayer;
}

impl ddd::Model for CollisionsBreadcrumbsModel {
    type View = CollisionsBreadcrumbsView;
}
