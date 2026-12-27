use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct AboveLeftTooltipView {
    pub text: String,
}

impl Layer for AboveLeftTooltipView {
    type Layer = PresentationLayer;
}

impl View for AboveLeftTooltipView {}
