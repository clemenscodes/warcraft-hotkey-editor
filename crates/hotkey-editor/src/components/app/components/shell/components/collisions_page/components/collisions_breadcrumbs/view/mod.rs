use super::CollisionsBreadcrumbs;
use super::model::CollisionsBreadcrumbsModel;
use crate::components::app::components::shell::components::shared::breadcrumbs::BreadcrumbView;
use browser_kit::frame::Render;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq, Default)]
pub struct CollisionsBreadcrumbsView {
    pub breadcrumbs: Vec<BreadcrumbView>,
}

impl Layer for CollisionsBreadcrumbsView {
    type Layer = PresentationLayer;
}

impl View for CollisionsBreadcrumbsView {}

impl Render for CollisionsBreadcrumbsView {
    type Model = CollisionsBreadcrumbsModel;
    type Output = Element;
    fn render(&self) -> Self::Output {
        let breadcrumbs = self.breadcrumbs.clone();
        rsx! {
            CollisionsBreadcrumbs {
                breadcrumbs,
            }
        }
    }
}

impl ddd::Layered for CollisionsBreadcrumbsView {
    type Layer = ddd::PresentationLayer;
}

impl ddd::View for CollisionsBreadcrumbsView {}
