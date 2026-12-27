use super::super::shared::template_card::TemplateCardView;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct TemplateGalleryView {
    pub cards: Vec<TemplateCardView>,
}

impl Layer for TemplateGalleryView {
    type Layer = PresentationLayer;
}

impl View for TemplateGalleryView {}
