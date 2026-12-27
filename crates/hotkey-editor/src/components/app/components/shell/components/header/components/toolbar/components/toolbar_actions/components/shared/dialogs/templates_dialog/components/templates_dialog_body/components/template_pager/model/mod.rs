use super::view::TemplatePagerView;
use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::shared::dialogs::templates_dialog::components::templates_dialog_body::components::shared::template_card::TemplateCardView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::model::Model;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::layer::Layer;

#[derive(Props, Clone, PartialEq)]
pub struct TemplatePagerModel {
    pub cards: Vec<TemplateCardView>,
}

impl From<&TemplatePagerView> for TemplatePagerModel {
    fn from(view: &TemplatePagerView) -> Self {
        let TemplatePagerView { cards } = view.clone();
        Self { cards }
    }
}

impl Layer for TemplatePagerModel {
    type Layer = PresentationLayer;
}

impl Model for TemplatePagerModel {
    type View = TemplatePagerView;
}
