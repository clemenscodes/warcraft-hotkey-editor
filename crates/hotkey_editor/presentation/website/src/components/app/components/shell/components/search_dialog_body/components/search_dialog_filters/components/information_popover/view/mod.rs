use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct InformationPopoverView {
    pub text: &'static str,
}

impl Layer for InformationPopoverView {
    type Layer = PresentationLayer;
}

impl View for InformationPopoverView {}
