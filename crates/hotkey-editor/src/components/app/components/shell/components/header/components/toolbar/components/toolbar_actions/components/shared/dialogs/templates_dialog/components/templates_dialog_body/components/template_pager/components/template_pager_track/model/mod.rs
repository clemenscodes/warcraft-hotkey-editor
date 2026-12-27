use super::view::TemplatePagerTrackView;
use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::shared::dialogs::templates_dialog::components::templates_dialog_body::components::shared::template_card::TemplateCardView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::model::Model;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::layer::Layer;

#[derive(Props, Clone, PartialEq)]
pub struct TemplatePagerTrackModel {
    pub cards: Vec<TemplateCardView>,
}

impl From<&TemplatePagerTrackView> for TemplatePagerTrackModel {
    fn from(view: &TemplatePagerTrackView) -> Self {
        let TemplatePagerTrackView { cards } = view.clone();
        Self { cards }
    }
}

impl Layer for TemplatePagerTrackModel {
    type Layer = PresentationLayer;
}

impl Model for TemplatePagerTrackModel {
    type View = TemplatePagerTrackView;
}
