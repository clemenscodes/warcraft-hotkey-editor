use super::view::RegenerationHeadingView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct RegenerationHeadingModel {
    pub text: &'static str,
}

impl From<&RegenerationHeadingView> for RegenerationHeadingModel {
    fn from(view: &RegenerationHeadingView) -> Self {
        let RegenerationHeadingView { text } = view.clone();
        Self { text }
    }
}

impl Layer for RegenerationHeadingModel {
    type Layer = PresentationLayer;
}

impl Model for RegenerationHeadingModel {
    type View = RegenerationHeadingView;
}
