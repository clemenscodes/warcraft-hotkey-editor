use super::view::ResolvePagerCardsView;
use crate::components::app::components::shell::components::resolve_page::presentation::{
    MoveSection, UnresolvedView,
};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct ResolvePagerCardsModel {
    pub section: Option<MoveSection>,
    pub obstacles: Vec<UnresolvedView>,
}

impl From<&ResolvePagerCardsView> for ResolvePagerCardsModel {
    fn from(view: &ResolvePagerCardsView) -> Self {
        let ResolvePagerCardsView { section, obstacles } = view.clone();
        Self { section, obstacles }
    }
}

impl Layer for ResolvePagerCardsModel {
    type Layer = PresentationLayer;
}

impl Model for ResolvePagerCardsModel {
    type View = ResolvePagerCardsView;
}
