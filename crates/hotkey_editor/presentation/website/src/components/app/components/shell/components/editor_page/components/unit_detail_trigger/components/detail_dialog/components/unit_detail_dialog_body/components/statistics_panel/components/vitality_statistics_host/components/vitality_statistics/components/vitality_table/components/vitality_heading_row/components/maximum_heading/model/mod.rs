use super::view::MaximumHeadingView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct MaximumHeadingModel {
    pub text: &'static str,
}

impl From<&MaximumHeadingView> for MaximumHeadingModel {
    fn from(view: &MaximumHeadingView) -> Self {
        let MaximumHeadingView { text } = view.clone();
        Self { text }
    }
}

impl Layer for MaximumHeadingModel {
    type Layer = PresentationLayer;
}

impl Model for MaximumHeadingModel {
    type View = MaximumHeadingView;
}
