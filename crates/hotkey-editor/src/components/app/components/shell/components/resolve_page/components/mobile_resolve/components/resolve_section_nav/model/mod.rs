use super::view::ResolveSectionNavView;
use crate::components::app::components::shell::components::breadcrumbs::BreadcrumbView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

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
