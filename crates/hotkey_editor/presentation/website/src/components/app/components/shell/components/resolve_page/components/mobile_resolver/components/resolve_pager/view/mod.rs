use crate::components::app::components::shell::components::resolve_page::presentation::{
    MoveSection, UnresolvedView,
};
use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct ResolvePagerView {
    pub section: Option<MoveSection>,
    pub obstacles: Vec<UnresolvedView>,
}

impl Layer for ResolvePagerView {
    type Layer = PresentationLayer;
}

impl View for ResolvePagerView {}
