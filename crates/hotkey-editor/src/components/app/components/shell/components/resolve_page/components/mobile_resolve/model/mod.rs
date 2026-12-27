use super::view::MobileResolveView;
use crate::components::app::components::shell::components::breadcrumbs::BreadcrumbView;
use crate::components::app::components::shell::components::resolve_page::presentation::{
    MoveSection, UnresolvedView,
};
use dioxus::prelude::{EventHandler, MouseEvent, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct MobileResolveModel {
    #[props(into)]
    pub moves_text: String,
    pub unresolved_count: usize,
    pub run_state: bool,
    pub on_apply: EventHandler<MouseEvent>,
    pub breadcrumbs: Vec<BreadcrumbView>,
    pub section: Option<MoveSection>,
    pub obstacles: Vec<UnresolvedView>,
}

impl From<&MobileResolveView> for MobileResolveModel {
    fn from(view: &MobileResolveView) -> Self {
        let MobileResolveView {
            moves_text,
            unresolved_count,
            run_state,
            on_apply,
            breadcrumbs,
            section,
            obstacles,
        } = view.clone();
        Self {
            moves_text,
            unresolved_count,
            run_state,
            on_apply,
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
