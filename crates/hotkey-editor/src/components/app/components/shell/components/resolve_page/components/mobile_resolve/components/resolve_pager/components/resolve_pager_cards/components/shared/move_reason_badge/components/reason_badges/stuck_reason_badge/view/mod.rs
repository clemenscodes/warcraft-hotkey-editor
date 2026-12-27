use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct StuckReasonBadgeView {
    pub label: String,
}

impl Layer for StuckReasonBadgeView {
    type Layer = PresentationLayer;
}

impl View for StuckReasonBadgeView {}
