use crate::components::app::components::shell::components::resolve_page::presentation::ReasonKind;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct CauseBadgeView {
    pub kind: ReasonKind,
    pub label: String,
}

impl Layer for CauseBadgeView {
    type Layer = PresentationLayer;
}

impl View for CauseBadgeView {}
