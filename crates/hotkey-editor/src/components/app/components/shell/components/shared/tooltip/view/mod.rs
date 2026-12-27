use super::state::{TooltipAnchor, TooltipPlacement};
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct TooltipView {
    pub text: String,
    pub placement: TooltipPlacement,
    pub anchor: TooltipAnchor,
}

impl Layer for TooltipView {
    type Layer = PresentationLayer;
}

impl View for TooltipView {}
