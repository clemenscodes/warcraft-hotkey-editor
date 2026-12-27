use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct GapPullReasonBadgeView {
    pub label: String,
}

impl Layer for GapPullReasonBadgeView {
    type Layer = PresentationLayer;
}

impl View for GapPullReasonBadgeView {}
