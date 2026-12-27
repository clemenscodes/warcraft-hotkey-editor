use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct InfoPopoverBubbleView {
    pub text: &'static str,
    pub departure_state: bool,
}

impl Layer for InfoPopoverBubbleView {
    type Layer = PresentationLayer;
}

impl View for InfoPopoverBubbleView {}
