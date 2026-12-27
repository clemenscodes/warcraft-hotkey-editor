use super::view::ResolvePagerCardsView;
use crate::components::app::components::shell::components::resolve_page::presentation::{
    MoveSection, UnresolvedView,
};
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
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
