use super::view::DisclaimerTextView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct DisclaimerTextModel {
    pub text: &'static str,
}

impl From<&DisclaimerTextView> for DisclaimerTextModel {
    fn from(view: &DisclaimerTextView) -> Self {
        let DisclaimerTextView { text } = view.clone();
        Self { text }
    }
}

impl Layer for DisclaimerTextModel {
    type Layer = PresentationLayer;
}

impl Model for DisclaimerTextModel {
    type View = DisclaimerTextView;
}
