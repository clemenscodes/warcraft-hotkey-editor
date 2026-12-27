use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct TierLabelView {
    pub text: String,
}

impl Layer for TierLabelView {
    type Layer = PresentationLayer;
}

impl View for TierLabelView {}
