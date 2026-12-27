use super::view::ResolvePagerView;
use crate::components::app::components::shell::components::resolve_page::presentation::{
    MoveSection, UnresolvedView,
};
use dioxus::prelude::*;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct ResolvePagerModel {
    pub section: Option<MoveSection>,
    pub unresolved: Vec<UnresolvedView>,
}

impl From<&ResolvePagerView> for ResolvePagerModel {
    fn from(view: &ResolvePagerView) -> Self {
        let ResolvePagerView {
            section,
            unresolved,
        } = view.clone();
        Self {
            section,
            unresolved,
        }
    }
}

impl Layer for ResolvePagerModel {
    type Layer = PresentationLayer;
}

impl Model for ResolvePagerModel {
    type View = ResolvePagerView;
}
