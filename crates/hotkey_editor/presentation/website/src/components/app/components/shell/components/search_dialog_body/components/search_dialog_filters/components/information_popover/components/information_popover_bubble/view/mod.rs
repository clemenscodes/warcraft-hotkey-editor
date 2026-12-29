use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct InformationPopoverBubbleView {
    pub text: &'static str,
    pub departure_state: bool,
}

impl Layer for InformationPopoverBubbleView {
    type Layer = PresentationLayer;
}

impl View for InformationPopoverBubbleView {}
