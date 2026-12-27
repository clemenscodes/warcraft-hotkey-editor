use super::view::TemplateCardDescriptionView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct TemplateCardDescriptionModel {
    #[props(into)]
    pub description: String,
}

impl From<&TemplateCardDescriptionView> for TemplateCardDescriptionModel {
    fn from(view: &TemplateCardDescriptionView) -> Self {
        let TemplateCardDescriptionView { description } = view.clone();
        Self { description }
    }
}

impl Layer for TemplateCardDescriptionModel {
    type Layer = PresentationLayer;
}

impl Model for TemplateCardDescriptionModel {
    type View = TemplateCardDescriptionView;
}
