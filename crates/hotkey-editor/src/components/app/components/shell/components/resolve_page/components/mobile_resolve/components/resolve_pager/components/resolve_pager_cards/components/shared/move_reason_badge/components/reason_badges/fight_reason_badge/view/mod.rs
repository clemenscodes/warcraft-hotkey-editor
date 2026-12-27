use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct FightReasonBadgeView {
    pub label: String,
}

impl Layer for FightReasonBadgeView {
    type Layer = PresentationLayer;
}

impl View for FightReasonBadgeView {}
