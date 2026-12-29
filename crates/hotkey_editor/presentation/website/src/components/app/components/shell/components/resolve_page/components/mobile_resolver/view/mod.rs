use crate::components::app::components::shell::components::breadcrumbs::Breadcrumb;
use crate::components::app::components::shell::components::resolve_page::presentation::{
    MoveSection, UnresolvedView,
};
use dioxus::prelude::{EventHandler, MouseEvent, Props};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct MobileResolveView {
    #[props(into)]
    pub moves_text: String,
    pub unresolved_count: usize,
    pub adoption_state: bool,
    pub adoption_handler: EventHandler<MouseEvent>,
    pub breadcrumbs: Vec<Breadcrumb>,
    pub section: Option<MoveSection>,
    pub obstacles: Vec<UnresolvedView>,
}

impl Layer for MobileResolveView {
    type Layer = PresentationLayer;
}

impl View for MobileResolveView {}
