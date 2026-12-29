use super::CollisionsBreadcrumbs;
use crate::components::app::components::shell::components::breadcrumbs::Breadcrumb;
use browser_application::frame::Region;
use dioxus::prelude::{Element, Props, rsx};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq, Default)]
pub struct CollisionsBreadcrumbsView {
    pub breadcrumbs: Vec<Breadcrumb>,
}

impl Layer for CollisionsBreadcrumbsView {
    type Layer = PresentationLayer;
}

impl View for CollisionsBreadcrumbsView {}

impl Region for CollisionsBreadcrumbsView {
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
