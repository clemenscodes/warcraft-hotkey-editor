use crate::components::app::components::shell::components::resolve_page::presentation::ReasonKind;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct MoveReasonBadgeView {
    pub kind: ReasonKind,
    pub label: String,
}

impl Layer for MoveReasonBadgeView {
    type Layer = PresentationLayer;
}

impl View for MoveReasonBadgeView {}
