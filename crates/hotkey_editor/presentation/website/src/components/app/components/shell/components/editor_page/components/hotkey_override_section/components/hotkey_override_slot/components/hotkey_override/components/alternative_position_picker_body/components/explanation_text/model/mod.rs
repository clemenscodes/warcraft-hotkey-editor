use super::view::ExplanationTextView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct ExplanationTextModel {
    pub text: String,
}

impl From<&ExplanationTextView> for ExplanationTextModel {
    fn from(view: &ExplanationTextView) -> Self {
        let ExplanationTextView { text } = view.clone();
        Self { text }
    }
}

impl Layer for ExplanationTextModel {
    type Layer = PresentationLayer;
}

impl Model for ExplanationTextModel {
    type View = ExplanationTextView;
}
