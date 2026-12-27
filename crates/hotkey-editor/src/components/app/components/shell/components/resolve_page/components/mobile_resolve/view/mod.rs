use crate::components::app::components::shell::components::breadcrumbs::BreadcrumbView;
use crate::components::app::components::shell::components::resolve_page::presentation::{
    MoveSection, UnresolvedView,
};
use dioxus::prelude::{EventHandler, MouseEvent};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct MobileResolveView {
    pub moves_text: String,
    pub unresolved_count: usize,
    pub run_state: bool,
    pub on_apply: EventHandler<MouseEvent>,
    pub breadcrumbs: Vec<BreadcrumbView>,
    pub section: Option<MoveSection>,
    pub obstacles: Vec<UnresolvedView>,
}

impl Layer for MobileResolveView {
    type Layer = PresentationLayer;
}

impl View for MobileResolveView {}
