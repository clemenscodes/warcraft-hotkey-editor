use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct SectionCountView {
    pub count: usize,
}

impl Layer for SectionCountView {
    type Layer = PresentationLayer;
}

impl View for SectionCountView {}
