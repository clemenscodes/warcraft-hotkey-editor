use super::components::shared::template_card::TemplateCardView;
use super::view::TemplatesDialogBodyView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct TemplatesDialogBodyModel {
    pub cards: Vec<TemplateCardView>,
}

impl From<&TemplatesDialogBodyView> for TemplatesDialogBodyModel {
    fn from(view: &TemplatesDialogBodyView) -> Self {
        let TemplatesDialogBodyView { cards } = view.clone();
        Self { cards }
    }
}

impl Layer for TemplatesDialogBodyModel {
    type Layer = PresentationLayer;
}

impl Model for TemplatesDialogBodyModel {
    type View = TemplatesDialogBodyView;
}

impl ddd::Layered for TemplatesDialogBodyModel {
    type Layer = ddd::PresentationLayer;
}

impl ddd::Model for TemplatesDialogBodyModel {
    type View = TemplatesDialogBodyView;
}
