use super::view::SectionNavigationView;
use crate::components::app::components::shell::components::breadcrumbs::Breadcrumb;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct SectionNavigationModel {
    pub breadcrumbs: Vec<Breadcrumb>,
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
