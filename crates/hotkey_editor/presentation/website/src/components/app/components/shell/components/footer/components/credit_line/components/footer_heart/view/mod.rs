use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct FooterHeartView {
    pub graphic: &'static str,
}

impl Layer for FooterHeartView {
    type Layer = PresentationLayer;
}

impl View for FooterHeartView {}
