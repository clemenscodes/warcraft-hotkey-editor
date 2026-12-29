use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct GroupLabelView {
    pub label: &'static str,
}

impl Layer for GroupLabelView {
    type Layer = PresentationLayer;
}

impl View for GroupLabelView {}
