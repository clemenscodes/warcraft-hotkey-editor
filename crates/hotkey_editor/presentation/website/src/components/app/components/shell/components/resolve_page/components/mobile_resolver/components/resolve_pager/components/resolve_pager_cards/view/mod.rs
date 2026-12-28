use crate::components::app::components::shell::components::resolve_page::presentation::{
    MoveSection, UnresolvedView,
};
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct ResolvePagerCardsView {
    pub section: Option<MoveSection>,
    pub obstacles: Vec<UnresolvedView>,
}

impl Layer for ResolvePagerCardsView {
    type Layer = PresentationLayer;
}

impl View for ResolvePagerCardsView {}
