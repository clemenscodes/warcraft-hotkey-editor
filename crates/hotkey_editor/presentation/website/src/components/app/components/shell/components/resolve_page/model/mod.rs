use super::view::ResolvePageView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct ResolvePageModel {
    pub entry: Option<String>,
}

impl From<&ResolvePageView> for ResolvePageModel {
    fn from(view: &ResolvePageView) -> Self {
        let ResolvePageView { entry } = view.clone();
        Self { entry }
    }
}

impl Layer for ResolvePageModel {
    type Layer = PresentationLayer;
}

impl Model for ResolvePageModel {
    type View = ResolvePageView;
}
