use super::view::BodyTextView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct BodyTextModel {
    pub text: String,
}

impl From<&BodyTextView> for BodyTextModel {
    fn from(view: &BodyTextView) -> Self {
        let BodyTextView { text } = view.clone();
        Self { text }
    }
}

impl Layer for BodyTextModel {
    type Layer = PresentationLayer;
}

impl Model for BodyTextModel {
    type View = BodyTextView;
}
