use super::view::DescriptionTextView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct DescriptionTextModel {
    pub text: String,
}

impl From<&DescriptionTextView> for DescriptionTextModel {
    fn from(view: &DescriptionTextView) -> Self {
        let DescriptionTextView { text } = view.clone();
        Self { text }
    }
}

impl Layer for DescriptionTextModel {
    type Layer = PresentationLayer;
}

impl Model for DescriptionTextModel {
    type View = DescriptionTextView;
}
