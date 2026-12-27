use super::super::template_card::TemplateCardView;
use super::view::GalleryGridView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct GalleryGridModel {
    pub cards: Vec<TemplateCardView>,
}

impl From<&GalleryGridView> for GalleryGridModel {
    fn from(view: &GalleryGridView) -> Self {
        let GalleryGridView { cards } = view.clone();
        Self { cards }
    }
}

impl Layer for GalleryGridModel {
    type Layer = PresentationLayer;
}

impl Model for GalleryGridModel {
    type View = GalleryGridView;
}
