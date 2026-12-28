use crate::components::app::components::shell::components::resolve_page::presentation::UnresolvedView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct UnresolvedRowView {
    pub unresolved_view: UnresolvedView,
}

impl Layer for UnresolvedRowView {
    type Layer = PresentationLayer;
}

impl View for UnresolvedRowView {}
