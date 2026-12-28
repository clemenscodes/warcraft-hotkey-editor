use super::view::TemplateCardNameView;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Clone, PartialEq)]
pub struct TemplateCardNameModel {
    pub name: String,
}

impl From<&TemplateCardNameView> for TemplateCardNameModel {
    fn from(view: &TemplateCardNameView) -> Self {
        let TemplateCardNameView { name } = view.clone();
        Self { name }
    }
}

impl Layer for TemplateCardNameModel {
    type Layer = PresentationLayer;
}

impl Model for TemplateCardNameModel {
    type View = TemplateCardNameView;
}
