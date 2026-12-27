use super::view::ResolveSectionNavView;
use crate::components::app::components::shell::components::shared::breadcrumbs::BreadcrumbView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct ResolveSectionNavModel {
    pub breadcrumbs: Vec<BreadcrumbView>,
}

impl From<&ResolveSectionNavView> for ResolveSectionNavModel {
    fn from(view: &ResolveSectionNavView) -> Self {
        let ResolveSectionNavView { breadcrumbs } = view.clone();
        Self { breadcrumbs }
    }
}

impl Layer for ResolveSectionNavModel {
    type Layer = PresentationLayer;
}

impl Model for ResolveSectionNavModel {
    type View = ResolveSectionNavView;
}
