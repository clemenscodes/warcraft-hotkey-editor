use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct SwitchLabelView {
    pub text: &'static str,
    pub popover_text: &'static str,
}

impl Layer for SwitchLabelView {
    type Layer = PresentationLayer;
}

impl View for SwitchLabelView {}
