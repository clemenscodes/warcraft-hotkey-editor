use super::view::TemplateCardTextView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct TemplateCardTextModel {
    pub name: String,
    pub description: String,
}

impl From<&TemplateCardTextView> for TemplateCardTextModel {
    fn from(view: &TemplateCardTextView) -> Self {
        let TemplateCardTextView { name, description } = view.clone();
        Self { name, description }
    }
}

impl Layer for TemplateCardTextModel {
    type Layer = PresentationLayer;
}

impl Model for TemplateCardTextModel {
    type View = TemplateCardTextView;
}
