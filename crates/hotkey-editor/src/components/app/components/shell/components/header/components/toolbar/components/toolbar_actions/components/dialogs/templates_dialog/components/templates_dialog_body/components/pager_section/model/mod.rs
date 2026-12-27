use super::view::PagerSectionView;
use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::dialogs::templates_dialog::components::templates_dialog_body::components::template_card::TemplateCardView;
use dioxus::prelude::{Props};
use domain_driven_design_core::model::Model;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::layer::Layer;

#[derive(Props, Clone, PartialEq)]
pub struct PagerSectionModel {
    pub cards: Vec<TemplateCardView>,
}

impl From<&PagerSectionView> for PagerSectionModel {
    fn from(view: &PagerSectionView) -> Self {
        let PagerSectionView { cards } = view.clone();
        Self { cards }
    }
}

impl Layer for PagerSectionModel {
    type Layer = PresentationLayer;
}

impl Model for PagerSectionModel {
    type View = PagerSectionView;
}
