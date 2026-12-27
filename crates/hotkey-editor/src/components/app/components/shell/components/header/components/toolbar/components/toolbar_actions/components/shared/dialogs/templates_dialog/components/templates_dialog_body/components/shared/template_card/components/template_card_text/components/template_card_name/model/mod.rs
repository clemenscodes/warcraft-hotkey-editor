use super::view::TemplateCardNameView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct TemplateCardNameModel {
    #[props(into)]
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
