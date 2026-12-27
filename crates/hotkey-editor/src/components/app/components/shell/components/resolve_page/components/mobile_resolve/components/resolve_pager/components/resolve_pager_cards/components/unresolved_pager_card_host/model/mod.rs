use super::view::UnresolvedPagerCardHostView;
use crate::components::app::components::shell::components::resolve_page::presentation::UnresolvedView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct UnresolvedPagerCardHostModel {
    pub unresolved_view: UnresolvedView,
}

impl From<&UnresolvedPagerCardHostView> for UnresolvedPagerCardHostModel {
    fn from(view: &UnresolvedPagerCardHostView) -> Self {
        let UnresolvedPagerCardHostView { unresolved_view } = view.clone();
        Self { unresolved_view }
    }
}

impl Layer for UnresolvedPagerCardHostModel {
    type Layer = PresentationLayer;
}

impl Model for UnresolvedPagerCardHostModel {
    type View = UnresolvedPagerCardHostView;
}
