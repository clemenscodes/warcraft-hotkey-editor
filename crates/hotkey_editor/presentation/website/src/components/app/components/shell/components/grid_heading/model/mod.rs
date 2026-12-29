use super::view::GridHeadingView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct GridHeadingModel {
    pub heading: &'static str,
}

impl From<&GridHeadingView> for GridHeadingModel {
    fn from(view: &GridHeadingView) -> Self {
        let GridHeadingView { heading } = view.clone();
        Self { heading }
    }
}

impl Layer for GridHeadingModel {
    type Layer = PresentationLayer;
}

impl Model for GridHeadingModel {
    type View = GridHeadingView;
}
