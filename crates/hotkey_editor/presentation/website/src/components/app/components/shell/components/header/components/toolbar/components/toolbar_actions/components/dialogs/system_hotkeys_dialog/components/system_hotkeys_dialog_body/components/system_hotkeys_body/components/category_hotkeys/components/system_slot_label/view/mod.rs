use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct SystemSlotLabelView {
    #[props(into)]
    pub text: String,
}

impl Layer for SystemSlotLabelView {
    type Layer = PresentationLayer;
}

impl View for SystemSlotLabelView {}
