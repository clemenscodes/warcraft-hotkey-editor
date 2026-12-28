use super::super::template_card::TemplateCardView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct GalleryGridView {
    pub cards: Vec<TemplateCardView>,
}

impl Layer for GalleryGridView {
    type Layer = PresentationLayer;
}

impl View for GalleryGridView {}
