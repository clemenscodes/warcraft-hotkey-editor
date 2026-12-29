use super::view::MobileResolveView;
use crate::components::app::components::shell::components::breadcrumbs::Breadcrumb;
use crate::components::app::components::shell::components::resolve_page::presentation::{
    MoveSection, UnresolvedView,
};
use dioxus::prelude::{EventHandler, MouseEvent};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct MobileResolveModel {
    pub moves_text: String,
    pub unresolved_count: usize,
    pub adoption_state: bool,
    pub adoption_handler: EventHandler<MouseEvent>,
    pub breadcrumbs: Vec<Breadcrumb>,
    pub section: Option<MoveSection>,
    pub obstacles: Vec<UnresolvedView>,
}

impl From<&MobileResolveView> for MobileResolveModel {
    fn from(view: &MobileResolveView) -> Self {
        let MobileResolveView {
            moves_text,
            unresolved_count,
            adoption_state,
            adoption_handler,
            breadcrumbs,
            section,
            obstacles,
        } = view.clone();
        Self {
            moves_text,
            unresolved_count,
            adoption_state,
            adoption_handler,
            breadcrumbs,
            section,
            obstacles,
        }
    }
}

impl Layer for MobileResolveModel {
    type Layer = PresentationLayer;
}

impl Model for MobileResolveModel {
    type View = MobileResolveView;
}
