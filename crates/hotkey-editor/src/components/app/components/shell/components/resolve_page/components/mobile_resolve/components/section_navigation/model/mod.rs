use super::view::SectionNavigationView;
use crate::components::app::components::shell::components::breadcrumbs::BreadcrumbView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct SectionNavigationModel {
    pub breadcrumbs: Vec<BreadcrumbView>,
}

impl From<&SectionNavigationView> for SectionNavigationModel {
    fn from(view: &SectionNavigationView) -> Self {
        let SectionNavigationView { breadcrumbs } = view.clone();
        Self { breadcrumbs }
    }
}

impl Layer for SectionNavigationModel {
    type Layer = PresentationLayer;
}

impl Model for SectionNavigationModel {
    type View = SectionNavigationView;
}
