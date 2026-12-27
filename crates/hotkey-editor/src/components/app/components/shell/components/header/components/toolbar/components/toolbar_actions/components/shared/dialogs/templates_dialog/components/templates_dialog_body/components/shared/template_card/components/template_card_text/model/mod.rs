use super::view::TemplateCardTextView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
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
