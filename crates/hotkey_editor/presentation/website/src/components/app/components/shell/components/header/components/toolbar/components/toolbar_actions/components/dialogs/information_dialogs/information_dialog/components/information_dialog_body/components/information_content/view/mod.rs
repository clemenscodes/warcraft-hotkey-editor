use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct InformationContentView {
    pub introduction: &'static str,
    pub caution: Option<&'static str>,
}

impl Layer for InformationContentView {
    type Layer = PresentationLayer;
}

impl View for InformationContentView {}
