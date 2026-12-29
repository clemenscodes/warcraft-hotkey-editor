use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct TierLabelView {
    pub text: String,
}

impl Layer for TierLabelView {
    type Layer = PresentationLayer;
}

impl View for TierLabelView {}
