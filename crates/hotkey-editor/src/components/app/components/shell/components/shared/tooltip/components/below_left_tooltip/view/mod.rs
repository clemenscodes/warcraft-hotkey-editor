use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct BelowLeftTooltipView {
    pub text: String,
}

impl Layer for BelowLeftTooltipView {
    type Layer = PresentationLayer;
}

impl View for BelowLeftTooltipView {}
