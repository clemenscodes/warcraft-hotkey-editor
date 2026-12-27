use super::view::UnresolvedRowView;
use crate::components::app::components::shell::components::resolve_page::presentation::UnresolvedView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct UnresolvedRowModel {
    pub unresolved_view: UnresolvedView,
}

impl From<&UnresolvedRowView> for UnresolvedRowModel {
    fn from(view: &UnresolvedRowView) -> Self {
        let UnresolvedRowView { unresolved_view } = view.clone();
        Self { unresolved_view }
    }
}

impl Layer for UnresolvedRowModel {
    type Layer = PresentationLayer;
}

impl Model for UnresolvedRowModel {
    type View = UnresolvedRowView;
}
