use crate::components::app::components::shell::components::resolve_page::presentation::UnresolvedView;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct UnresolvedPagerCardHostView {
    pub unresolved_view: UnresolvedView,
}

impl Layer for UnresolvedPagerCardHostView {
    type Layer = PresentationLayer;
}

impl View for UnresolvedPagerCardHostView {}
