use super::super::shared::template_card::TemplateCardView;
use super::view::TemplateGalleryView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct TemplateGalleryModel {
    pub cards: Vec<TemplateCardView>,
}

impl From<&TemplateGalleryView> for TemplateGalleryModel {
    fn from(view: &TemplateGalleryView) -> Self {
        let TemplateGalleryView { cards } = view.clone();
        Self { cards }
    }
}

impl Layer for TemplateGalleryModel {
    type Layer = PresentationLayer;
}

impl Model for TemplateGalleryModel {
    type View = TemplateGalleryView;
}
