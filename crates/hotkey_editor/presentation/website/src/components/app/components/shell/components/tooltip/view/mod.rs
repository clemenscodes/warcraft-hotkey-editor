use super::state::{TooltipAnchor, TooltipPosition};
use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct TooltipView {
    pub text: String,
    #[props(default)]
    pub tooltip_position: TooltipPosition,
    #[props(default)]
    pub anchor: TooltipAnchor,
}

impl Layer for TooltipView {
    type Layer = PresentationLayer;
}

impl View for TooltipView {}
