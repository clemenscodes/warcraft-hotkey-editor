use super::state::{TooltipAnchor, TooltipPosition};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct TooltipView {
    pub text: String,
    pub tooltip_position: TooltipPosition,
    pub anchor: TooltipAnchor,
}

impl Layer for TooltipView {
    type Layer = PresentationLayer;
}

impl View for TooltipView {}
