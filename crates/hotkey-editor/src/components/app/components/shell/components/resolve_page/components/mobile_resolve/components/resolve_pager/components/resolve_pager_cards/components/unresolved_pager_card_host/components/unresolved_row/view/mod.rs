use crate::components::app::components::shell::components::resolve_page::presentation::UnresolvedView;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct UnresolvedRowView {
    pub unresolved_view: UnresolvedView,
}

impl Layer for UnresolvedRowView {
    type Layer = PresentationLayer;
}

impl View for UnresolvedRowView {}
