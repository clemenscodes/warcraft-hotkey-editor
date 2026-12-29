use super::super::template_card::TemplateCardView;
use super::view::GalleryGridView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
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
