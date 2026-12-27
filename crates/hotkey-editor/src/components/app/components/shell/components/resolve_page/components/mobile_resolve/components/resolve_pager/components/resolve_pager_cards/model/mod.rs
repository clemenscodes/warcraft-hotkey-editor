use super::view::ResolvePagerCardsView;
use crate::components::app::components::shell::components::resolve_page::presentation::{
    MoveSection, UnresolvedView,
};
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct ResolvePagerCardsModel {
    pub section: Option<MoveSection>,
    pub unresolved: Vec<UnresolvedView>,
}

impl From<&ResolvePagerCardsView> for ResolvePagerCardsModel {
    fn from(view: &ResolvePagerCardsView) -> Self {
        let ResolvePagerCardsView {
            section,
            unresolved,
        } = view.clone();
        Self {
            section,
            unresolved,
        }
    }
}

impl Layer for ResolvePagerCardsModel {
    type Layer = PresentationLayer;
}

impl Model for ResolvePagerCardsModel {
    type View = ResolvePagerCardsView;
}
